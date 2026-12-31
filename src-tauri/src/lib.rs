//! PureDesk —— 轻量级 Windows 桌面整理收纳工具。
//!
//! 设计原则（对标“元气桌面整理”的核心能力，去掉一切商业化负担）：
//! - 一键整理：按扩展名/文件夹规则把桌面文件移入 `桌面\纯净桌面\<分类>`；
//! - 收纳盒：每个分类一个无边框透明小窗，永久钉在桌面层（普通窗口之下）；
//! - 自动整理：监听桌面目录，新文件自动归位；
//! - 纯本地：无账号、无广告、无后台上报，配置就是一个 JSON。

mod commands;
mod config;
#[cfg(windows)]
mod icons;
mod deckwin;
#[cfg(windows)]
mod deckdrop;
mod logging;
mod organize;
mod proxy;
mod scan;
mod state;
mod watcher;
mod winutil;

use state::AppState;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

pub fn run() {
    logging::install_panic_hook();
    logging::log_line("app starting");
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                        let id = shortcut.to_string();
                        match id.as_str() {
                            // Ctrl+Alt+G：一键整理
                            "Ctrl+Alt+G" | "ctrl+alt+g" => {
                                let app = app.clone();
                                std::thread::spawn(move || {
                                    let Some(state) = app.try_state::<AppState>() else {
                                        return;
                                    };
                                    let cfg = state.config_read().clone();
                                    let guard = state.move_guard();
                                    let report = organize::organize_desktop(&cfg, None);
                                    drop(guard);
                                    crate::refresh_storage_visibility(&app);
                                    let _ = app.emit("organize-report", &report);
                                    let _ = app.emit("scan-changed", ());
                                    let _ = app.emit("boxes-changed", ());
                                });
                            }
                            // Ctrl+Alt+D：显示/隐藏主面板
                            "Ctrl+Alt+D" | "ctrl+alt+d" => {
                                if let Some(w) = app.get_webview_window("main") {
                                    if w.is_visible().unwrap_or(false) {
                                        let _ = w.hide();
                                    } else {
                                        show_main(app);
                                    }
                                }
                            }
                            // Ctrl+Alt+O：展开/收起月台（岛仔「全局呼出快捷键」吸纳）
                            "Ctrl+Alt+O" | "ctrl+alt+o" => {
                                if let Some(w) = app.get_webview_window("deck") {
                                    let is_expanded = w.outer_size().map(|s| s.height > 60).unwrap_or(false);
                                    let _ = crate::deckwin::set_expanded(app, !is_expanded);
                                    crate::logging::log_line(&format!("deck toggle via Ctrl+Alt+O -> {}", !is_expanded));
                                }
                            }
                            // Ctrl+Alt+P：翻转月台鼠标穿透（穿透后月台点不到，靠此切回）
                            "Ctrl+Alt+P" | "ctrl+alt+p" => {
                                let next = crate::deckwin::toggle_passthrough(app).unwrap_or(false);
                                crate::logging::log_line(&format!(
                                    "deck passthrough toggled via Ctrl+Alt+P -> {next}"
                                ));
                            }
                            _ => {}
                        }
                    }
                })
                .build(),
        )
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::scan_desktop,
            commands::log_event,
            commands::get_runtime_info,
            commands::delete_to_trash,
            commands::rename_item,
            commands::organize_desktop,
            commands::organize_category,
            commands::create_box,
            commands::delete_box,
            commands::organize_paths,
            commands::deck_drop_organize,
            commands::restore_paths,
            commands::restore_all,
            commands::undo_last_organize,
            commands::repair_storage,
            commands::open_path,
            commands::reveal_path,
            commands::get_icons,
            commands::get_config,
            commands::save_config,
            commands::show_main_panel,
            commands::set_box_icon_size,
            commands::set_autostart,
            commands::get_autostart,
            commands::deck_expand,
            commands::set_deck_behavior,
            commands::set_deck_visible,
            commands::set_deck_appearance,
            commands::hide_main,
            commands::quit_app,
        ])
        .on_window_event(on_window_event)
        .setup(|app| {
            let handle = app.handle().clone();
            // 首启保护：创建收纳盒目录会触发监听事件，
            // 抑制数秒内的自动整理，避免“一打开就搬光桌面”的惊吓。
            app.state::<AppState>().suppress_auto_organize(8);
    // 单盒模型迁移（一次性，必须在创建盒子窗口之前）：
    // 预设分类停用、旧分类内容并入收纳盒
    {
        let state = app.state::<AppState>();
        let mut cfg = state.config_write();
        let n = organize::migrate_single_box_files(&mut cfg);
        drop(cfg);
            if n > 0 {
                if let Err(e) = state.persist_config() {
                    logging::log_line(&format!("migration config save failed: {e}"));
                }
                logging::log_line(&format!("migration merged {n} items"));
            }
    // 收纳目录改名迁移（一次性）：桌面整理→纯净桌面、收纳盒→收纳月台
    // 老用户升级后自动搬家；全新安装无老目录时只对齐 inbox 目录名
    {
        let state = app.state::<AppState>();
        let mut cfg = state.config_write();
        let before = cfg.migrated_storage_rename;
        organize::migrate_storage_rename(&mut cfg);
        drop(cfg);
        if !before {
            if let Err(e) = state.persist_config() {
                logging::log_line(&format!("storage rename config save failed: {e}"));
            }
            logging::log_line("storage rename migration: done");
        }
    }
    }
    // 存储区自愈：清理历史上“目录被搬进自身子树”产生的嵌套骨架
    // （必须发生在扫描/建盒之前，避免垃圾结构进入盒子视图）
    {
        let state = app.state::<AppState>();
        let cfg = state.config_read().clone();
        let (removed, rescued) = organize::cleanup_nested_storage_junk(&cfg);
        if removed + rescued > 0 {
            logging::log_line(&format!(
                "startup self-heal: removed {removed} skeletons, rescued {rescued} copies"
            ));
        }
    }
            logging::log_line("setup: begin");
            // 僵尸 WebView2 清理：上一次被强杀/崩溃的实例可能留下 msedgewebview2
            // 孤儿进程锁住 EBWebView 数据目录（HRESULT 0x800700AA「资源在使用中」）。
            // 必须在新建任何窗口之前清掉它们。
            #[cfg(windows)]
            {
                if let Some(n) = winutil::kill_stale_webview2() {
                    logging::log_line(&format!("killed {n} stale webview2 process(es) before startup"));
                }
            }
            // 低完整性处置（经典故障 0x800700AA 的另一类根因）：
            // 源码树/所在盘被打 Low Mandatory Label 时，dev exe 原地运行即 Low IL
            // 进程，WebView2 数据目录在 No-Write-Up 策略下写不进缓存/锁文件
            // （主/temp/自定义路径全部「资源在使用中」，且系统里没有僵尸
            // msedgewebview2——kill_stale 恒为 0）。
            // 现策略：Low-IL 时 best-effort 给数据目录授 Low-IL 写 SACL
            // （icacls /setintegritylevel L/OI/CI，等价谷歌 SDDL `S:(ML;OICI;NW;;;LW)`），
            // 成功与否都不拦路——SACL 可能已被外部授好，直接走 12 次重试建窗，
            // 真失败时下方 `build` 兜底 `show_fatal` 仍写明低完整性处置指引。
            // 仅 Windows 有完整性级别概念；macOS WKWebView 无此限制，块整体不编译。
            #[cfg(windows)]
            {
                let il = winutil::current_integrity_level();
                // 无条件记录完整性级别（含 Medium/High/unknown=0），
                // 让日志可区分「检测失败(0)」与「真 Low」——两者处置不同
                logging::log_line(&format!(
                    "integrity level 0x{il:X} ({})",
                    winutil::il_category(il)
                ));
                // 低完整性（经典故障 0x800700AA 的另一类根因）：
                // 源码树/所在盘被打 Low Mandatory Label 时，dev exe 原地运行即
                // Low-IL 进程。MIC No-Write-Up 下，Low 进程写不进任何 Medium 标签
                // 的目录（%LOCALAPPDATA% 主目录、%TEMP% 根、共享 temp EBWebView 全都
                // 建不了新目录也写不了已有文件）→ WebView2 初始化 12 次全报
                // 「资源在使用中」。
                // 根治（已做进 resolve_webview_data_dir）：Low-IL 时改用 exe 同级的
                // 专用 `puredesk-low` 目录（源码树本身是 Low 标签、本 Low 进程在其中
                // 创建的一切自动 Low 可写），与共享目录零交叉。建窗时自动落到该目录。
                // 仅 Windows 有完整性级别概念；macOS WKWebView 无此限制，块整体不编译。
                if winutil::is_low_integrity(il) {
                    logging::log_line(
                        "Low-IL: WebView2 will use an exe-side dedicated data dir (no shared-dir SACL needed)",
                    );
                }
            }
            // 锁释放等待：刚杀僵尸/刚崩溃退出时，WebView2 的用户数据目录句柄
            // 有短暂释放延迟，立即建窗会撞 0x800700AA。仅 Windows 需要。
            #[cfg(windows)]
            {
                std::thread::sleep(Duration::from_millis(1500));
                logging::log_line("waited 1.5s for webview2 lock release");
            }
            create_main_window(&handle)?;
            logging::log_line("setup: main window ok");
            setup_tray(&handle)?;
            logging::log_line("setup: tray ok");
            // 代理环境变量审计（"死代理"事故复盘）：继承到的陈旧代理变量
            // （旧 explorer 链条残留，端口已无监听）不会瘫痪本软件（纯本地收纳、
            // 自身不出站请求），但会拖累 WebView2 引导器/未来出站流量。
            // 启动即记录诊断：来源变量名 + 清洗后的值 + 可达性结论。
            match proxy::self_check() {
                proxy::ProxyStatus::Absent => {}
                proxy::ProxyStatus::Reachable { url, source } => {
                    logging::log_line(&format!("proxy audit: {source}={url} reachable"));
                }
                proxy::ProxyStatus::Unreachable { url, source } => {
                    logging::log_line(&format!(
                        "proxy audit: {source}={url} UNREACHABLE (no listener) — degraded to direct; \
                         fix: correct the proxy / clear the stale env var / restart explorer"
                    ));
                }
                proxy::ProxyStatus::UnsupportedScheme { raw, scheme } => {
                    logging::log_line(&format!(
                        "proxy audit: unsupported scheme '{scheme}' in proxy value ({raw}) — not routed"
                    ));
                }
            }
            watcher::spawn(handle.clone());
            spawn_geom_flusher(handle.clone());
            // 全局快捷键
            {
                use tauri_plugin_global_shortcut::GlobalShortcutExt as _;
                let gs = handle.global_shortcut();
                if let Err(e) = gs.register("ctrl+alt+g") {
                    logging::log_line(&format!("register ctrl+alt+g failed: {e}"));
                }
                if let Err(e) = gs.register("ctrl+alt+d") {
                    logging::log_line(&format!("register ctrl+alt+d failed: {e}"));
                }
                if let Err(e) = gs.register("ctrl+alt+o") {
                    logging::log_line(&format!("register ctrl+alt+o failed: {e}"));
                }
                if let Err(e) = gs.register("ctrl+alt+p") {
                    logging::log_line(&format!("register ctrl+alt+p failed: {e}"));
                }
            }
            // 主面板与托盘可用即可；盒子窗口已并入月台（v0.5 月台化），
            // 不再有独立 box-* 窗口需要同步。
            logging::log_line("setup: boxes ok");
            // 月台创建失败同样不拖垮应用：主面板/托盘保持可用
            if let Err(e) = deckwin::sync(&handle) {
                logging::log_line(&format!("setup: deck sync failed (recoverable): {e}"));
            }
            logging::log_line("setup: deck ok");
            // 月台行为开关按配置套用（点击穿透 / 截屏隐藏 / 多屏跟随 / 边缘停靠），幂等
            deckwin::apply_behavior(&handle);
            // 月台的全屏避让线程：前台全屏应用盖住屏幕时让位隐藏，退出后自动恢复
            deckwin::spawn_avoider(handle.clone());
            refresh_storage_visibility(&handle);
            // 月台「拖入即收纳」：wry 内置拖放目标只在 webview 创建瞬间枚举子窗口，
            // 而透明置顶窗的 Chrome 子窗口是 WebView2 异步创建的（注册时扑空），
            // 因此由 deckdrop 在窗口稳定后多轮补注 OLE IDropTarget。
            // 同时前端 wry 拖放事件（deck.ts）也接了 deck_drop_organize，双路兜底。
            #[cfg(windows)]
            deckdrop::schedule_injection(handle.clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .unwrap_or_else(|e| {
            // 启动失败显性化：release 无控制台，静默 panic 对用户是「窗口没出来就没了」。
            // 弹窗写明失败原因 + 日志位置 + 处置建议（原地以低权限运行 exe 是最常见诱因），
            // 用户点确定后进程以非零码退出，而不是无声消失。
            let msg = e.to_string();
            logging::log_line(&format!("FATAL: app build failed: {msg}"));
            winutil::show_fatal(
                "PureDesk 启动失败",
                &format!(
                    "主窗口创建失败：{msg}\n\n\
                     详情与诊断信息见日志：{}\n\n\
                     建议：\
                     · 不要直接双击仓库/压缩包里的 exe（低权限运行会写不进桌面与配置目录）\
                     \n\
                     · 用安装包安装后从开始菜单/桌面快捷方式启动\n\
                     · 或复制 exe 到磁盘根目录后以正常权限运行",
                    logging::log_file().display()
                ),
            );
            std::process::exit(1);
        });
    app.run(|_handle, event| {
        if let tauri::RunEvent::Exit = event {
            // 进程结束兜底：无论运行中是否选了「隐藏收纳文件夹」，退出时都恢复可见——
            // 收纳区里的快捷方式/文件必须始终能直接从桌面使用，软件关了桌面不能残废
            let cfg = config::load();
            let storage = scan::resolve_storage_root(&cfg);
            if storage.is_dir() && winutil::set_hidden(&storage, false) {
                logging::log_line("exit: storage folder restored to visible");
            }
        }
    });
}

fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// WebView2 用户数据目录：优先便携模式环境变量，其次 %LOCALAPPDATA%，
/// 再降级到 exe 同目录 / %TEMP%——任何环境下都不至于无声崩溃。
/// 注意：目录必须实测「可写」才算可用（目录已存在时 create_dir_all 直接成功，
/// 但低完整性令牌进程无法写入 %LOCALAPPDATA%）。
fn probe_writable(dir: &std::path::Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".write-probe-{}", std::process::id()));
    // 注意：Windows 上「创建文件」必须带 GENERIC_WRITE，缺 `.write(true)` 时
    // OpenOptions 不授任何写权限 → 恒报「creating or truncating a file
    // requires write or append access」（历史 bug：曾导致所有候选目录被误判
    // 不可写、静默全落到 temp 兜底）。
    match std::fs::OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

pub fn resolve_webview_data_dir(app: &tauri::AppHandle) -> std::path::PathBuf {
    use tauri::Manager;
    if let Ok(p) = std::env::var("PUREDESK_DATA_DIR") {
        let p = PathBuf::from(p.trim());
        if !p.as_os_str().is_empty() && probe_writable(&p) {
            logging::log_line(&format!("webview data dir (env): {}", p.display()));
            return p;
        }
    }
    // 低完整性（Low-IL）专用目录：源码树/所在盘被打 Low Mandatory Label 时，
    // dev exe 原地运行即 Low-IL 进程。MIC No-Write-Up 下，Low 进程写不进任何
    // Medium 标签的目录（%LOCALAPPDATA% 主目录、%TEMP% 根）——既建不了新目录
    // 也写不了已有目录里的文件（No-Write-Up 同时挡「向下写」）→ WebView2
    // 初始化 12 次全报 0x800700AA。唯一可靠可写区是 Low 标签的源码树（exe
    // 所在目录，本 Low 进程创建的一切自动 Low 标签、全程可写）。故 Low 时
    // 直接用 exe 同级的专用目录 `puredesk-low`（而非 %TEMP%/共享候选），
    // 重启后沿用同一目录（缓存稳定）。Medium-IL（正常安装 / dev:copy 副本）
    // 不走此分支，零改动。
    if winutil::is_low_integrity(winutil::current_integrity_level()) {
        let low_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_default()
            .join("puredesk-low");
        if !low_dir.as_os_str().is_empty() && probe_writable(&low_dir) {
            logging::log_line(&format!("webview data dir (Low-IL dedicated): {}", low_dir.display()));
            return low_dir;
        }
        logging::log_line("Low-IL dedicated dir not writable; falling back to shared candidates");
    }
    let primary = app
        .path()
        .app_local_data_dir()
        .map(|d| d.join("EBWebView"))
        .unwrap_or_else(|_| PathBuf::from("EBWebView"));
    if probe_writable(&primary) {
        logging::log_line(&format!("webview data dir: {}", primary.display()));
        return primary;
    }
    let fallback = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_default()
        .join("webview-data");
    if !fallback.as_os_str().is_empty() && probe_writable(&fallback) {
        logging::log_line(&format!(
            "webview data dir (exe fallback): {}",
            fallback.display()
        ));
        return fallback;
    }
    let temp = std::env::temp_dir().join("com.puredesk.app").join("EBWebView");
    let _ = std::fs::create_dir_all(&temp);
    logging::log_line(&format!("webview data dir (temp fallback): {}", temp.display()));
    temp
}

/// WebView2 数据目录/资源在旧实例退出后有短暂释放延迟，
/// 快速重启时创建会报“资源占用”→ 自动重试直至成功或超时。
const WEBVIEW_RETRY: usize = 12;
const WEBVIEW_RETRY_DELAY_MS: u64 = 600;

fn create_main_window(app: &tauri::AppHandle) -> Result<(), String> {
    let dir = resolve_webview_data_dir(app);
    let mut last_err: Option<tauri::Error> = None;
    for attempt in 1..=WEBVIEW_RETRY {
        let builder = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
            .title("PureDesk · 桌面收纳")
            .inner_size(960.0, 700.0)
            .min_inner_size(800.0, 560.0)
            .center()
            .resizable(true)
            .decorations(false)
            .transparent(true)
            .visible(true)
            // 主面板不进任务栏：关闭/隐藏后彻底靠托盘（时钟旁）呼出与退出，
            // 与月台窗口一致，避免「窗口关不掉、进程只能靠任务栏 X」的死局
            .skip_taskbar(true)
            .data_directory(dir.clone());
        match builder.build() {
            Ok(_) => {
                if attempt > 1 {
                    logging::log_line(&format!("main window created on attempt {attempt}"));
                }
                return Ok(());
            }
            Err(e) => {
                logging::log_line(&format!(
                    "main window create attempt {attempt}/{WEBVIEW_RETRY} failed: {e}"
                ));
                last_err = Some(e);
                std::thread::sleep(Duration::from_millis(WEBVIEW_RETRY_DELAY_MS));
            }
        }
    }
    Err(last_err
        .map(|e| e.to_string())
        .unwrap_or_else(|| "window create retries exhausted".to_string()))
}

fn setup_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "显示主面板", true, None::<&str>)?;
    let organize_now = MenuItem::with_id(app, "organize", "立即整理桌面", true, None::<&str>)?;
    let restore_all = MenuItem::with_id(app, "restore_all", "一键还原桌面", true, None::<&str>)?;
    let deck = MenuItem::with_id(app, "deck", "显示/隐藏月台", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出 PureDesk", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &organize_now, &restore_all, &deck, &quit])?;

    TrayIconBuilder::with_id("puredesk-tray")
        .icon(app.default_window_icon().expect("missing app icon").clone())
        .tooltip("PureDesk · 桌面收纳")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => show_main(app),
            "organize" => {
                let app = app.clone();
                std::thread::spawn(move || {
                    let Some(state) = app.try_state::<AppState>() else {
                        return;
                    };
                    let cfg = state.config_read().clone();
                    let guard = state.move_guard();
                    let report = organize::organize_desktop(&cfg, None);
                    drop(guard);
                    crate::refresh_storage_visibility(&app);
                    let _ = app.emit("organize-report", &report);
                    let _ = app.emit("scan-changed", ());
                    let _ = app.emit("boxes-changed", ());
                });
            }
            "restore_all" => {
                let app = app.clone();
                std::thread::spawn(move || {
                    let Some(state) = app.try_state::<AppState>() else {
                        return;
                    };
                    state.suppress_auto_organize(8);
                    let cfg = state.config_read().clone();
                    let guard = state.move_guard();
                    let report = organize::restore_all_to_desktop(&cfg);
                    drop(guard);
                    crate::refresh_storage_visibility(&app);
                    let _ = app.emit("organize-report", &report);
                    let _ = app.emit("scan-changed", ());
                    let _ = app.emit("boxes-changed", ());
                });
            }
            "deck" => {
                let app = app.clone();
                std::thread::spawn(move || {
                    let Some(state) = app.try_state::<AppState>() else {
                        return;
                    };
                    let cur = state.config_read().deck.enabled;
                    if let Err(e) = deckwin::set_visible(&app, !cur) {
                        logging::log_line(&format!("toggle deck failed: {e}"));
                    }
                    let _ = app.emit("scan-changed", ());
                });
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

fn on_window_event(window: &tauri::Window, event: &WindowEvent) {
    let label = window.label().to_string();
    let is_deck = label == deckwin::LABEL;
    if !is_deck && label != "main" {
        return;
    }
    match event {
        WindowEvent::Moved(pos) => {
            if is_deck {
                // 月台被拖到新位置（前端 startDragging）→ 持久化 x/y（逻辑像素），重启沿用
                let scale = window.scale_factor().unwrap_or(1.0);
                let app = window.app_handle();
                let state = app.state::<AppState>();
                {
                    let mut cfg = state.config_write();
                    cfg.deck.x = pos.x as f64 / scale;
                    cfg.deck.y = pos.y as f64 / scale;
                }
                state.geom_dirty.store(true, Ordering::Relaxed);
            }
        }
        WindowEvent::CloseRequested { api, .. } => {
            if is_deck {
                // 月台：关闭=隐藏（常驻小组件；Alt+F4 / 系统关闭请求都不退出）
                api.prevent_close();
                let _ = window.hide();
            } else {
                // 主面板：按用户设置的关闭行为（最小化到托盘 / 结束进程）
                let exit = window
                    .app_handle()
                    .try_state::<AppState>()
                    .map(|s| s.config_read().close_action == "exit")
                    .unwrap_or(false);
                if exit {
                    logging::log_line("main window closed with exit action, bye");
                    window.app_handle().exit(0);
                } else {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        }
        _ => {}
    }
}

/// 按设置隐藏/显示桌面上的收纳文件夹（一键整理后桌面真正干净）
pub fn refresh_storage_visibility(app: &tauri::AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let cfg = state.config_read().clone();
    let storage = scan::resolve_storage_root(&cfg);
    if !storage.exists() {
        return;
    }
    if winutil::set_hidden(&storage, cfg.hide_storage_folder) {
        logging::log_line(&format!("storage folder hidden={}", cfg.hide_storage_folder));
    } else {
        logging::log_line("storage folder visibility change failed (permission?)");
    }
}

/// 盒子拖动时几何信息高频变化，由后台线程低频落盘
fn spawn_geom_flusher(app: tauri::AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(700));
        // 应用退出（state 释放）后结束线程（防闪退）
        let Some(state) = app.try_state::<AppState>() else {
            return;
        };
        if let Err(e) = state.flush_if_dirty() {
            logging::log_line(&format!("geometry config save failed: {e}"));
        }
    });
}
