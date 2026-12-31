//! 月台：屏幕顶部的常驻状态胶囊（悬浮于桌面之上，展示收纳区全局状态）。
//! 平时收起只显示计数，鼠标靠近向下展开收纳明细与快捷操作；
//! 整理动作发生时胶囊播放活动动画；全屏应用在前台时自动让位。
//! 与收纳盒（钉底、普通窗口之下）相反：月台常驻置顶。

use crate::state::AppState;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub const LABEL: &str = "deck";
/// 收起态胶囊尺寸（逻辑像素）
pub const DECK_W: f64 = 190.0;
pub const DECK_H: f64 = 40.0;
/// 展开态尺寸（面板向下延伸，顶边与中心 x 不动）
pub const DECK_W_EXP: f64 = 340.0;
pub const DECK_H_EXP: f64 = 340.0;
/// 距屏幕顶部的偏移（逻辑像素）
const TOP_OFFSET: f64 = 8.0;
/// 窗口左右最小留白（防 clamp 后贴边压到内容）
const EDGE_GAP: f64 = 4.0;

/// 展开窗口重锚定：顶边不动、中心 x 对齐原胶囊中心
fn anchor_x(base_x: f64, base_w: f64, new_w: f64) -> f64 {
    base_x + (base_w - new_w) / 2.0
}

/// 越界保护：把窗口左上角 x 夹回屏幕内（多屏拓扑/分辨率变化后的兜底）
fn clamp_x(x: f64, w: f64, monitor_w: f64) -> f64 {
    if monitor_w <= w + EDGE_GAP * 2.0 {
        return (monitor_w - w).max(EDGE_GAP);
    }
    x.clamp(EDGE_GAP, monitor_w - w - EDGE_GAP)
}

/// 主屏逻辑宽度；取不到时返回 0（此时跳过 clamp，保持原值）
fn monitor_logical_width(app: &AppHandle) -> f64 {
    app.primary_monitor()
        .ok()
        .flatten()
        .map(|m| m.size().width as f64 / m.scale_factor())
        .unwrap_or(0.0)
}

/// 全屏候选判定（纯函数，便于单测）：无标题栏 + 非工具窗口 + 覆盖主屏。
/// 有标题栏的普通窗口与工具窗口（含本应用的月台/盒/主面板）都不算。
pub fn classify_fullscreen(style: i32, exstyle: i32, covers: bool) -> bool {
    const WS_CAPTION: i32 = 0x00C0_0000;
    const WS_EX_TOOLWINDOW: i32 = 0x0000_0080;
    style & WS_CAPTION == 0 && exstyle & WS_EX_TOOLWINDOW == 0 && covers
}

/// 矩形覆盖判定（纯函数）：窗口矩形 [l,t]-[r,b] 是否包含主屏 [sl,st]-[sr,sb]（tol 容差）
pub fn covers_primary(l: i32, t: i32, r: i32, b: i32, sl: i32, st: i32, sr: i32, sb: i32, tol: i32) -> bool {
    l <= sl + tol && t <= st + tol && r >= sr - tol && b >= sb - tol
}

/// 是否有前台全屏应用盖住主屏（游戏/视频/演示）。
/// 遍历顶层窗口：可见 + 非 cloaked（UWP 隐藏窗口）+ 无标题栏 + 非工具窗口 + 覆盖主屏 → 需要避让。
#[cfg(windows)]
fn fullscreen_covers_primary(app: &AppHandle) -> bool {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowLongPtrW, GetWindowRect, GWL_EXSTYLE, GWL_STYLE, IsWindowVisible,
    };
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    const WS_CAPTION: i32 = 0x00C0_0000;
    const WS_EX_TOOLWINDOW: i32 = 0x0000_0080;

    let Ok(Some(m)) = app.primary_monitor() else {
        return false;
    };
    // 物理像素比较（position/size 均为物理值）
    let sl = m.position().x;
    let st = m.position().y;
    let sr = sl + m.size().width as i32;
    let sb = st + m.size().height as i32;
    const TOL: i32 = 4;

    struct Scan { sl: i32, st: i32, sr: i32, sb: i32, found: bool }

    /// UWP/CoreWindow 常以「可见但 cloaked」状态挂在桌面层（设置、输入体验、
    /// 商店应用后台窗）：几何上铺满全屏，实际不可见。IsWindowVisible 检测不到
    /// cloaked，必须按 DWMWA_CLOAKED 显式排除，否则月台会被这些隐形窗口误触发让位。
    extern "system" fn is_cloaked(hwnd: *mut std::ffi::c_void) -> bool {
        let mut v: i32 = 0;
        let hr = unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED as u32,
                &mut v as *mut i32 as *mut _,
                std::mem::size_of::<i32>() as u32,
            )
        };
        hr == 0 && v != 0
    }

    unsafe extern "system" fn cb(hwnd: *mut std::ffi::c_void, lparam: isize) -> i32 {
        let s = &mut *(lparam as *mut Scan);
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        if is_cloaked(hwnd) {
            return 1; // 隐形 UWP 窗口不算全屏应用
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as i32;
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as i32;
        if style & WS_CAPTION != 0 || ex & WS_EX_TOOLWINDOW != 0 {
            return 1; // 普通窗口 / 工具窗口（含本应用窗口）都不是全屏候选
        }
        let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if GetWindowRect(hwnd, &mut r) == 0 {
            return 1;
        }
        if classify_fullscreen(style, ex, covers_primary(r.left, r.top, r.right, r.bottom, s.sl, s.st, s.sr, s.sb, TOL)) {
            s.found = true;
        }
        1
    }

    let mut s = Scan { sl, st, sr, sb, found: false };
    unsafe {
        let _ = EnumWindows(Some(cb), &mut s as *mut Scan as isize);
    }
    s.found
}

#[cfg(not(windows))]
fn fullscreen_covers_primary(_app: &AppHandle) -> bool {
    false
}

/// 全屏避让线程：前台有全屏应用时把月台让位隐藏，退出全屏后自动恢复。
pub fn spawn_avoider(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(800));
        // 应用退出（state 释放）后结束线程（与 geom_flusher 同一防闪退模式）
        let Some(state) = app.try_state::<AppState>() else {
            return;
        };
        let enabled = state.config_read().deck.enabled;
        drop(state);
        let covering = fullscreen_covers_primary(&app);
        let Some(w) = app.get_webview_window(LABEL) else {
            continue;
        };
        let should_show = enabled && !covering;
        if w.is_visible().unwrap_or(false) == should_show {
            continue;
        }
        let _ = if should_show {
            w.show()
        } else {
            w.hide()
        };
        crate::logging::log_line(&format!("deck avoider: {}", if should_show { "restored after fullscreen" } else { "hidden behind fullscreen" }));
    });
}

fn deck_cfg(state: &AppState) -> crate::config::DeckCfg {
    state.config_read().deck.clone()
}

/// 按配置同步月台窗口：启用且不存在则创建（顶部居中），停用则隐藏。
/// 失败由调用方决定是否容错（setup 中仅记日志，不拖垮主面板与盒子）。
pub fn sync(app: &AppHandle) -> Result<(), String> {
    let Some(state) = app.try_state::<AppState>() else {
        return Ok(());
    };
    let cfg = deck_cfg(&state);
    let existing = app.get_webview_window(LABEL);
    if !cfg.enabled {
        if let Some(w) = existing {
            let _ = w.hide();
        }
        return Ok(());
    }
    if existing.is_some() {
        return Ok(());
    }

    // 位置：配置未定位（0,0 哨兵）时按主屏顶部居中；已有配置则沿用并 clamp 防跑出屏幕
    let mon_w = monitor_logical_width(app);
    let (mut x, y) = if cfg.x == 0.0 && cfg.y == 0.0 {
        ((mon_w - DECK_W) / 2.0, TOP_OFFSET)
    } else {
        (cfg.x, cfg.y)
    };
    if mon_w > 0.0 {
        x = clamp_x(x, DECK_W, mon_w);
    }

    // WebView2 资源在旧实例退出后有释放延迟 → 创建失败自动重试（与盒子窗口同一策略）
    let mut win: Option<WebviewWindow> = None;
    let mut last_err = String::new();
    for attempt in 1..=crate::WEBVIEW_RETRY {
        let builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("index.html#/deck".into()))
            .title("PureDesk 月台")
            .inner_size(DECK_W, DECK_H)
            .position(x, y)
            .decorations(false)
            .transparent(true)
            .skip_taskbar(true)
            .shadow(false)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            .closable(false)
            .focused(false)
            .always_on_top(true)
            .visible(false) // 先隐藏，落位后再显示，避免闪烁
            .data_directory(crate::resolve_webview_data_dir(app));
        match builder.build() {
            Ok(w) => {
                if attempt > 1 {
                    crate::logging::log_line(&format!("deck window created on attempt {attempt}"));
                }
                win = Some(w);
                break;
            }
            Err(e) => {
                last_err = format!("attempt {attempt}: {e}");
                crate::logging::log_line(&format!("deck window create retry {attempt}: {e}"));
                std::thread::sleep(std::time::Duration::from_millis(crate::WEBVIEW_RETRY_DELAY_MS));
            }
        }
    }
    let win = win.ok_or_else(|| format!("deck window create failed: {last_err}"))?;

    // 首次定位后落盘，重启沿用（分辨率变化由 sync 的 clamp 兜底）
    if let Some(state) = app.try_state::<AppState>() {
        let mut cfgw = state.config_write();
        if cfgw.deck.x == 0.0 && cfgw.deck.y == 0.0 {
            cfgw.deck.x = x;
            cfgw.deck.y = y;
            drop(cfgw);
            if let Err(e) = state.persist_config() {
                crate::logging::log_line(&format!("initial deck position save failed: {e}"));
            }
        }
    }

    let _ = win.show();
    Ok(())
}

/// 月台外观设置：持久化主色/副色/透明度/位置，并把新位置即时应用到已存在的
/// 月台窗口（颜色与透明度由前端 CSS 变量消费——即时预览走前端 input 事件，
/// 重启/重新加载时 deck.ts 按 config 套用；后端只负责落盘 + 窗口重定位）。
pub fn set_appearance(
    app: &AppHandle,
    accent: Option<String>,
    accent2: Option<String>,
    opacity: f64,
    x: f64,
    y: f64,
) -> Result<(), String> {
    let op = opacity.clamp(0.2, 1.0);
    {
        let Some(state) = app.try_state::<AppState>() else {
            return Ok(());
        };
        let mut cfgw = state.config_write();
        cfgw.deck.accent = accent.as_ref().filter(|s| !s.trim().is_empty()).cloned();
        cfgw.deck.accent2 = accent2.as_ref().filter(|s| !s.trim().is_empty()).cloned();
        cfgw.deck.opacity = op;
        cfgw.deck.x = x;
        cfgw.deck.y = y;
        drop(cfgw);
        state.persist_config()?;
    }
    // 已有窗口则即时重定位（clamp 到主屏内，避免跑出屏幕；与 sync 同逻辑）
    if let Some(win) = app.get_webview_window(LABEL) {
        let mon_w = monitor_logical_width(app);
        let mut nx = x;
        if mon_w > 0.0 {
            nx = clamp_x(x, DECK_W, mon_w);
        }
        let _ = win.set_position(LogicalPosition::new(nx, y));
        crate::logging::log_line(&format!(
            "deck appearance: accent={accent:?} accent2={accent2:?} opacity={op} pos=({nx},{y})"
        ));
    } else {
        crate::logging::log_line(&format!("deck appearance saved (window not yet created): opacity={op} pos=({x},{y})"));
    }
    Ok(())
}

/// 翻转点击穿透（全局快捷键 Ctrl+Alt+P）：穿透开启后月台点不到，
/// 必须靠快捷键切回；返回翻转后的 passthrough 值。
pub fn toggle_passthrough(app: &AppHandle) -> Result<bool, String> {
    let next = !app
        .try_state::<AppState>()
        .map(|s| s.config_read().deck.passthrough)
        .unwrap_or(false);
    // 直接写落盘（绕过 set_behavior 的全量字段更新，避免覆盖其他开关）
    if let Some(state) = app.try_state::<AppState>() {
        let mut cfgw = state.config_write();
        cfgw.deck.passthrough = next;
        drop(cfgw);
        if let Err(e) = state.persist_config() {
            return Err(e);
        }
    }
    apply_behavior(app);
    crate::logging::log_line(&format!("deck passthrough toggled -> {next}"));
    Ok(next)
}

/// 月台行为开关：持久化 + 即时应用。参数 None = 保持当前值不改动，
/// 部分更新场景（如只改穿透）传其余为 None 即可，避免覆盖其他开关。
pub fn set_behavior(
    app: &AppHandle,
    passthrough: Option<bool>,
    capture_hidden: Option<bool>,
    follow_display: Option<bool>,
    click_expand: Option<bool>,
    edge_dock: Option<crate::config::EdgeDock>,
    passthrough_opacity: Option<f64>,
) -> Result<(), String> {
    {
        let Some(state) = app.try_state::<AppState>() else {
            return Ok(());
        };
        let mut cfgw = state.config_write();
        if let Some(v) = passthrough {
            cfgw.deck.passthrough = v;
        }
        if let Some(v) = capture_hidden {
            cfgw.deck.capture_hidden = v;
        }
        if let Some(v) = follow_display {
            cfgw.deck.follow_display = v;
        }
        if let Some(v) = click_expand {
            cfgw.deck.click_expand = v;
        }
        if let Some(v) = edge_dock {
            cfgw.deck.edge_dock = v;
        }
        if let Some(v) = passthrough_opacity {
            cfgw.deck.passthrough_opacity = v.clamp(0.1, 1.0);
        }
        drop(cfgw);
        state.persist_config()?;
    }
    // 按新配置即时应用（apply_behavior 会读刚落盘的配置并起跟随/边缘线程）
    apply_behavior(app);
    // 月台前端监听此事件刷新行为模式（点击展开/边缘停靠/穿透透明度），无需重启
    use tauri::Emitter as _;
    let _ = app.emit("config-changed", ());
    let cfg = app
        .try_state::<AppState>()
        .map(|s| s.config_read().deck.clone())
        .unwrap_or_default();
    crate::logging::log_line(&format!(
        "deck behavior: passthrough={} capture_hidden={} follow_display={} click_expand={} edge_dock={:?}",
        cfg.passthrough, cfg.capture_hidden, cfg.follow_display, cfg.click_expand, cfg.edge_dock
    ));
    Ok(())
}

/// 按当前配置把行为开关套到已存在的月台窗口上（启动时调用；幂等）。
pub fn apply_behavior(app: &AppHandle) {
    let Some(state) = app.try_state::<AppState>() else {
        return;
    };
    let cfg = state.config_read().deck.clone();
    drop(state);
    apply_behavior_to(app, &cfg);
    // 跟随 / 边缘线程不在这里无条件起：仅当配置为开时补起（线程内部已做幂等）
    if cfg.follow_display {
        spawn_follow_display(app.clone());
    }
    if !matches!(cfg.edge_dock, crate::config::EdgeDock::None) {
        spawn_edge_dock(app.clone());
    }
}

fn apply_behavior_to(app: &AppHandle, cfg: &crate::config::DeckCfg) {
    let Some(win) = app.get_webview_window(LABEL) else {
        crate::logging::log_line("deck apply_behavior: no deck window yet, will re-apply after creation");
        return;
    };
    #[cfg(windows)]
    {
        // 穿透/截屏隐藏都作用在顶层 HWND（Tauri 的 hwnd() 仅 Windows 有）；
        // 显式按开关值设置（true/false 都发，保证关闭时也能恢复）
        if let Ok(h) = win.hwnd() {
            let raw = h.0 as isize;
            if !crate::winutil::set_click_passthrough(raw, cfg.passthrough) {
                crate::logging::log_line("deck passthrough: SetWindowLongPtrW failed");
            }
            if !crate::winutil::set_window_capture_hidden(raw, cfg.capture_hidden) {
                // 旧系统无 WDA_EXCLUDEFROMCAPTURE（Win10 2004+）→ 无害降级
                crate::logging::log_line("deck capture-hidden not supported on this system");
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (win, cfg); // 非 Windows 平台行为开关不可用（no-op）
    }
    crate::logging::log_line(&format!(
        "deck behavior applied: passthrough={} capture_hidden={}",
        cfg.passthrough, cfg.capture_hidden
    ));
}

/// 关闭穿透/截屏隐藏由 `apply_behavior_to` 传 false 自动处理（双向对称），
/// 无需单独恢复函数。

/// 光标是否落在某显示器矩形内（纯函数，便于单测；坐标用逻辑/物理一致的整数）。
/// `cursor`=(cx,cy)，`mon`=(left, top, width, height)；矩形 [l,t) - [l+w, t+h)。
pub fn cursor_on_screen(cx: i32, cy: i32, mon: (i32, i32, i32, i32)) -> bool {
    let (l, t, w, h) = mon;
    cx >= l && cx < l + w && cy >= t && cy < t + h
}

/// 边缘停靠的隐藏/展开位置（纯函数，便于单测；全部逻辑像素）。
/// 月台停靠屏幕左/右/上边缘：隐藏时贴边只露出 8px「残影」，
/// 鼠标移到该边缘触发区后滑出到完整可见位置（展开 y = 顶部偏移）。
pub const EDGE_SLIVER: f64 = 8.0; // 隐藏时留在屏内的可见条宽（逻辑像素）
pub const EDGE_ZONE: f64 = 12.0; // 触发滑出的边缘热区深度（逻辑像素）

/// 目标屏内「展开位」：顶部居中（与 sync 首次定位同规则）
pub fn edge_dock_revealed(edge: &crate::config::EdgeDock, sl: f64, st: f64, sw: f64, sh: f64) -> (f64, f64) {
    let top_y = st + TOP_OFFSET;
    match edge {
        crate::config::EdgeDock::Left => (sl + EDGE_ZONE, top_y),
        crate::config::EdgeDock::Right => (sl + sw - DECK_W - EDGE_ZONE, top_y),
        crate::config::EdgeDock::Top => (sl + (sw - DECK_W) / 2.0, top_y),
        // 底部停靠：展开时落在底边（任务栏上方留 8px 余量），水平居中
        crate::config::EdgeDock::Bottom => (sl + (sw - DECK_W) / 2.0, st + sh - DECK_H - EDGE_ZONE),
        crate::config::EdgeDock::None => (sl, top_y),
    }
}

/// 目标屏内「隐藏位」：贴边只留 8px 残影
pub fn edge_dock_hidden(edge: &crate::config::EdgeDock, sl: f64, st: f64, sw: f64, sh: f64) -> (f64, f64) {
    match edge {
        crate::config::EdgeDock::Left => (sl + DECK_W - EDGE_SLIVER, st + TOP_OFFSET),
        crate::config::EdgeDock::Right => (sl + sw - EDGE_SLIVER, st + TOP_OFFSET),
        crate::config::EdgeDock::Top => (sl + (sw - DECK_W) / 2.0, st - DECK_H + EDGE_SLIVER),
        // 底部隐藏：贴底边只留 8px 残影（任务栏会覆盖其下方，月台残影仍可见）
        crate::config::EdgeDock::Bottom => (sl + (sw - DECK_W) / 2.0, st + sh - EDGE_SLIVER),
        crate::config::EdgeDock::None => (sl, st),
    }
}

/// 光标是否进入停靠边缘的触发热区（纯函数）：
/// 左/右缘取「最靠近该边的一列 + 整条边高」，上缘取「顶部一行 + 整行宽」。
pub fn cursor_in_edge_zone(
    edge: &crate::config::EdgeDock,
    cx: f64,
    cy: f64,
    sl: f64,
    st: f64,
    sw: f64,
    sh: f64,
) -> bool {
    match edge {
        crate::config::EdgeDock::Left => cx <= sl + EDGE_ZONE && cy >= st && cy <= st + sh,
        crate::config::EdgeDock::Right => cx >= sl + sw - EDGE_ZONE && cy >= st && cy <= st + sh,
        crate::config::EdgeDock::Top => cy <= st + EDGE_ZONE && cx >= sl && cx <= sl + sw,
        // 底部热区：贴底边的一行
        crate::config::EdgeDock::Bottom => cy >= st + sh - EDGE_ZONE && cx >= sl && cx <= sl + sw,
        crate::config::EdgeDock::None => false,
    }
}

static EDGE_DOCK_THREAD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 边缘自动隐藏线程（opt-in：仅当 config.deck.edge_dock != None 时工作）：
/// 月台平时停靠在屏幕边缘（只露 8px 残影），鼠标移到边缘热区后滑出，
/// 离开热区 ~1.2s 后滑回隐藏。线程幂等（FOLLOW 同款单次 spawn，
/// 配置变化时线程内按当前 edge_dock 动态启停）。
pub fn spawn_edge_dock(app: AppHandle) {
    use std::sync::atomic::Ordering;
    if EDGE_DOCK_THREAD.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let mut revealed = false;
        let mut initial = true; // 首轮强制落位到隐藏位（月台创建后在顶部居中，需先贴边）
        let mut leave_at: Option<std::time::Instant> = None;
        let mut last_dock = crate::config::EdgeDock::None; // 停靠边变化时重新落位
        loop {
            std::thread::sleep(std::time::Duration::from_millis(120));
            let Some(state) = app.try_state::<AppState>() else {
                return;
            };
            let (dock, enabled) = {
                let c = state.config_read().deck.clone();
                (c.edge_dock, c.enabled)
            };
            drop(state);
            // 停靠边刚被启用/切换：强制重新落位（旧位置可能在屏幕中央，不贴边）
            if dock != last_dock {
                last_dock = dock;
                initial = true;
                leave_at = None;
            }
            match dock {
                crate::config::EdgeDock::None => {
                    revealed = false;
                    leave_at = None;
                    continue;
                }
                _ => {}
            }
            if !enabled {
                continue;
            }
            let Ok(cursor) = app.cursor_position() else {
                continue;
            };
            let cx = cursor.x; // 物理像素
            let cy = cursor.y;
            // 月台所在屏：按当前窗口位置找显示器
            let Ok(mons) = app.available_monitors() else {
                continue;
            };
            let Some(win) = app.get_webview_window(LABEL) else {
                continue;
            };
            let Ok(pos) = win.outer_position() else {
                continue;
            };
            let Some(m) = mons.iter().find(|m| {
                let mp = m.position();
                cursor_on_screen(
                    pos.x,
                    pos.y,
                    (mp.x, mp.y, m.size().width as i32, m.size().height as i32),
                )
            }) else {
                continue;
            };
            let ms = m.scale_factor();
            let sl = m.position().x as f64 / ms;
            let st = m.position().y as f64 / ms;
            let sw = m.size().width as f64 / ms;
            let sh = m.size().height as f64 / ms;
            let in_zone = cursor_in_edge_zone(&dock, cx / ms, cy / ms, sl, st, sw, sh);
            let target = if in_zone {
                leave_at = None;
                true
            } else {
                match leave_at {
                    None => {
                        leave_at = Some(std::time::Instant::now());
                        false // 离开热区后的 1.2s 宽限期内保持展开
                    }
                    Some(t) if t.elapsed().as_secs_f64() < 1.2 => false,
                    _ => {
                        leave_at = None;
                        false
                    }
                }
            };
            // 全屏避让让位时不干预（avoider 线程独立控制显隐）
            // 首轮强制落位到隐藏位（月台刚创建在顶部居中，需先贴边）
            if !initial && revealed == target {
                continue;
            }
            initial = false;
            revealed = target;
            let (x, y) = if target {
                edge_dock_revealed(&dock, sl, st, sw, sh)
            } else {
                edge_dock_hidden(&dock, sl, st, sw, sh)
            };
            let _ = win.set_position(LogicalPosition::new(x, y));
            crate::logging::log_line(&format!(
                "deck edge-dock: {} -> ({x},{y})",
                if target { "revealed" } else { "hidden" }
            ));
        }
    });
}

/// dwell 决策（纯函数）：屏是否已变化、且自变化以来的停留是否满阈值。
/// 返回 true 表示「该移动了」。
pub fn dwell_decision(elapsed_ms: u64, dwell_ms: u64) -> bool {
    elapsed_ms >= dwell_ms
}

static FOLLOW_THREAD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// 多屏跟随（岛仔 dwell 模式）：光标离开月台所在屏并停留 ~450ms，月台整体
/// 平移过去；光标回来同理。仅当配置 follow_display 开启时生效（opt-in）。
/// 线程幂等：已启动则不重复 spawn。
pub fn spawn_follow_display(app: AppHandle) {
    use std::sync::atomic::Ordering;
    if FOLLOW_THREAD.swap(true, Ordering::SeqCst) {
        return; // 已在跑（线程内按配置动态启停，不重复 spawn）
    }
    std::thread::spawn(move || {
        let mut last_screen: Option<f64> = None; // 上次所在屏的逻辑左边界
        let mut dwell_since: Option<std::time::Instant> = None;
        const DWELL_MS: u64 = 450;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(120));
            let Some(state) = app.try_state::<AppState>() else {
                return;
            };
            let follow = state.config_read().deck.follow_display;
            drop(state);
            if !follow {
                last_screen = None;
                dwell_since = None;
                continue;
            }
            let Ok(cursor) = app.cursor_position() else {
                continue;
            };
            // 找到光标所在显示器
            let Ok(mons) = app.available_monitors() else {
                continue;
            };
            let cx = cursor.x as i32;
            let cy = cursor.y as i32;
            let Some(m) = mons.iter().find(|m| {
                let pos = m.position();
                let sz = m.size();
                cursor_on_screen(cx, cy, (pos.x, pos.y, sz.width as i32, sz.height as i32))
            }) else {
                continue;
            };
            let cur_left = m.position().x as f64 / m.scale_factor();
            let Some(win) = app.get_webview_window(LABEL) else {
                continue;
            };
            if last_screen == Some(cur_left) {
                dwell_since = None;
                continue;
            }
            // 屏变了：开始 dwell 计时，满 450ms 才真正移动（防光标一闪而过误移）
            match dwell_since {
                Some(t) if dwell_decision(t.elapsed().as_millis() as u64, DWELL_MS) => {
                    let (dx, dy) = move_deck_to_screen(&win, m);
                    last_screen = Some(cur_left);
                    dwell_since = None;
                    crate::logging::log_line(&format!(
                        "deck follow: moved to screen at {cur_left} ({dx},{dy})"
                    ));
                }
                None => dwell_since = Some(std::time::Instant::now()),
                _ => {}
            }
        }
    });
}

/// 把月台平移到目标屏顶部（该屏内水平居中，y 保持顶部偏移）；
/// 几何计算在此完成并即时 set_position，返回落定的逻辑坐标。
pub fn move_deck_to_screen(win: &WebviewWindow, m: &tauri::Monitor) -> (f64, f64) {
    let scale = win.scale_factor().unwrap_or(m.scale_factor());
    let pos = m.position(); // 物理像素
    let sz = m.size(); // 物理像素
    let sl_left = pos.x as f64 / scale;
    let sl_top = pos.y as f64 / scale;
    let sl_w = sz.width as f64 / scale;
    // 目标屏内居中（逻辑坐标，含该屏左边界）
    let center_x = sl_left + (sl_w - DECK_W) / 2.0;
    // clamp 到该屏范围：把中心点换算成屏内局部坐标走 clamp_x，再加回屏左边界
    let local = center_x - sl_left;
    let x = clamp_x(local, DECK_W, sl_w) + sl_left;
    let y = sl_top + TOP_OFFSET;
    let _ = win.set_position(LogicalPosition::new(x, y));
    (x, y)
}
/// 幂等：已是目标尺寸时直接返回，前端 hover 抖动不会造成反复 resize。
pub fn set_expanded(app: &AppHandle, expanded: bool) -> Result<(), String> {
    let Some(win) = app.get_webview_window(LABEL) else {
        return Ok(());
    };
    let (w, h) = if expanded { (DECK_W_EXP, DECK_H_EXP) } else { (DECK_W, DECK_H) };
    let scale = win.scale_factor().unwrap_or(1.0);
    let cur = win.outer_size().map_err(|e| e.to_string())?;
    if ((cur.height as f64 / scale) - h).abs() < 1.0 {
        return Ok(());
    }
    // 以当前窗口实际位置重锚：顶边不动、中心 x 对齐（兼容窗口位置被系统微调的情况）
    let pos = win.outer_position().map_err(|e| e.to_string())?;
    let base_x = pos.x as f64 / scale;
    let base_w = cur.width as f64 / scale;
    let cur_y = pos.y as f64 / scale;
    let mon_w = monitor_logical_width(app);
    let anchored = anchor_x(base_x, base_w, w);
    let nx = if mon_w > 0.0 { clamp_x(anchored, w, mon_w) } else { anchored };
    win.set_size(LogicalSize::new(w, h)).map_err(|e| e.to_string())?;
    win.set_position(LogicalPosition::new(nx, cur_y)).map_err(|e| e.to_string())?;
    Ok(())
}

/// 显示/隐藏月台（设置页与托盘共用；持久化到 config.deck.enabled）
pub fn set_visible(app: &AppHandle, visible: bool) -> Result<(), String> {
    {
        let Some(state) = app.try_state::<AppState>() else {
            return Ok(());
        };
        let mut cfgw = state.config_write();
        cfgw.deck.enabled = visible;
        drop(cfgw);
        state.persist_config()?;
    }
    if visible {
        match app.get_webview_window(LABEL) {
            Some(w) => {
                let _ = w.show();
            }
            None => sync(app)?,
        }
    } else if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.hide();
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_anchor_x_keeps_center() {
        // 收起(190) ↔ 展开(340)：中心对齐，顶边不动
        assert!((anchor_x(100.0, DECK_W, DECK_W_EXP) - (100.0 + (DECK_W - DECK_W_EXP) / 2.0)).abs() < 1e-9);
        assert!((anchor_x(100.0, DECK_W, DECK_W) - 100.0).abs() < 1e-9);
        let cx = anchor_x(100.0, DECK_W, DECK_W_EXP) + DECK_W_EXP / 2.0;
        assert!((cx - (100.0 + DECK_W / 2.0)).abs() < 1e-9);
    }

    #[test]
    fn test_clamp_x_bounds() {
        let mw = 1920.0;
        assert!((clamp_x(-50.0, DECK_W, mw) - EDGE_GAP).abs() < 1e-9);
        assert!((clamp_x(5000.0, DECK_W, mw) - (mw - DECK_W - EDGE_GAP)).abs() < 1e-9);
        assert!((clamp_x(865.0, DECK_W, mw) - 865.0).abs() < 1e-9);
        // 异常小的屏幕：贴左但不为负
        assert!((clamp_x(10.0, 300.0, 200.0) - 4.0).abs() < 1e-9);
    }

    #[test]
    fn test_expand_within_monitor_wide_enough() {
        // 1920 宽屏幕上展开 340 窗口：中心不变的往返
        let mon = 1920.0;
        let base_x = (mon - DECK_W) / 2.0;
        let exp_x = clamp_x(anchor_x(base_x, DECK_W, DECK_W_EXP), DECK_W_EXP, mon);
        assert!((exp_x + DECK_W_EXP / 2.0 - (base_x + DECK_W / 2.0)).abs() < 1e-9);
        // 极窄屏幕（宽度恰够展开）：clamp 后仍在屏内
        let exp_x2 = clamp_x(anchor_x(-10.0, DECK_W, DECK_W_EXP), DECK_W_EXP, 400.0);
        assert!(exp_x2 >= EDGE_GAP && exp_x2 + DECK_W_EXP <= 400.0);
    }

    const WS_CAPTION_T: i32 = 0x00C0_0000;
    const WS_EX_TOOL_T: i32 = 0x0000_0080;

    #[test]
    fn test_classify_fullscreen_rules() {
        // 无标题栏 + 非工具窗口 + 覆盖主屏 → 全屏候选
        assert!(classify_fullscreen(0, 0, true));
        // 有标题栏的普通窗口 → 不是
        assert!(!classify_fullscreen(WS_CAPTION_T, 0, true));
        // 工具窗口（本应用的月台/盒/主面板都是）→ 不是
        assert!(!classify_fullscreen(0, WS_EX_TOOL_T, true));
        // 不覆盖主屏 → 不是
        assert!(!classify_fullscreen(0, 0, false));
    }

    #[test]
    fn test_covers_primary_rules() {
        let tol = 4;
        // 完全覆盖
        assert!(covers_primary(0, 0, 1920, 1080, 0, 0, 1920, 1080, tol));
        // 容差内覆盖（任务栏差几像素）
        assert!(covers_primary(0, 0, 1920, 1076, 0, 0, 1920, 1080, tol));
        // 没铺满右边 → 不覆盖
        assert!(!covers_primary(0, 0, 960, 1080, 0, 0, 1920, 1080, tol));
        // 窗口在主屏之外的另一屏 → 不覆盖
        assert!(!covers_primary(1920, 0, 3840, 1080, 0, 0, 1920, 1080, tol));
        // 主屏在第二屏位置
        assert!(covers_primary(0, 0, 3840, 2160, 1920, 0, 3840, 1080, tol));
    }

    #[test]
    fn test_cursor_on_screen_rules() {
        // 屏 A = 主屏 [0,0,1920,1080)
        let a = (0, 0, 1920, 1080);
        // 屏 B = 右侧副屏 [1920,0,2560,1440)
        let b = (1920, 0, 2560, 1440);
        // 屏内
        assert!(cursor_on_screen(10, 10, a));
        assert!(cursor_on_screen(1919, 1079, a)); // 最大合法坐标（不含右/下边界）
        assert!(cursor_on_screen(2000, 100, b));
        // 右边界外（= 屏右边界本身不算屏内）
        assert!(!cursor_on_screen(1920, 100, a));
        // 副屏内、主屏外
        assert!(!cursor_on_screen(2000, 100, a));
        assert!(cursor_on_screen(4479, 1439, b));
        // 负坐标（左上屏）
        let neg = (-1920, 0, 1920, 1080);
        assert!(cursor_on_screen(-10, 10, neg));
        assert!(!cursor_on_screen(0, 10, neg));
    }

    #[test]
    fn test_dwell_decision_rules() {
        // 未到阈值
        assert!(!dwell_decision(449, 450));
        // 刚好阈值
        assert!(dwell_decision(450, 450));
        // 超过阈值
        assert!(dwell_decision(1000, 450));
        // 0ms
        assert!(!dwell_decision(0, 450));
    }

    use crate::config::EdgeDock;

    #[test]
    fn test_edge_dock_positions() {
        // 屏 = 左边界 0, 上 0, 宽 1920, 高 1080
        let (sl, st, sw, sh) = (0.0, 0.0, 1920.0, 1080.0);
        // 左缘：隐藏时贴左只留 8px 残影（x = 190-8=182），展开时完整 190 宽在左热区内
        let (hx, hy) = edge_dock_hidden(&EdgeDock::Left, sl, st, sw, sh);
        assert!((hx - (DECK_W - EDGE_SLIVER)).abs() < 1e-9);
        assert!((hy - (st + TOP_OFFSET)).abs() < 1e-9);
        let (rx, ry) = edge_dock_revealed(&EdgeDock::Left, sl, st, sw, sh);
        assert!((rx - (sl + EDGE_ZONE)).abs() < 1e-9);
        assert!((ry - (st + TOP_OFFSET)).abs() < 1e-9);
        // 右缘：隐藏时 x = 1920-8=1912
        let (hx, _) = edge_dock_hidden(&EdgeDock::Right, sl, st, sw, sh);
        assert!((hx - (sw - EDGE_SLIVER)).abs() < 1e-9);
        // 上缘：隐藏时上移出屏（y = -40+8=-32，只露 8px）
        let (_, hy) = edge_dock_hidden(&EdgeDock::Top, sl, st, sw, sh);
        assert!((hy - (st - DECK_H + EDGE_SLIVER)).abs() < 1e-9);
        // 底缘：展开时落在屏内底部（y = 1080-40-12），隐藏时贴底留 8px
        let (_, ryb) = edge_dock_revealed(&EdgeDock::Bottom, sl, st, sw, sh);
        assert!((ryb - (sh - DECK_H - EDGE_ZONE)).abs() < 1e-9);
        let (hxb, hyb) = edge_dock_hidden(&EdgeDock::Bottom, sl, st, sw, sh);
        assert!((hyb - (sh - EDGE_SLIVER)).abs() < 1e-9);
        assert!((hxb - (sl + (sw - DECK_W) / 2.0)).abs() < 1e-9);
        // 未停靠（None）：隐藏位=原位置（不位移）
        let (nx, ny) = edge_dock_hidden(&EdgeDock::None, sl, st, sw, sh);
        assert_eq!((nx, ny), (sl, st));
    }

    #[test]
    fn test_cursor_in_edge_zone_rules() {
        let (sl, st, sw, sh) = (0.0, 0.0, 1920.0, 1080.0);
        // 左缘热区：x<=12 且全高
        assert!(cursor_in_edge_zone(&EdgeDock::Left, 2.0, 540.0, sl, st, sw, sh));
        assert!(cursor_in_edge_zone(&EdgeDock::Left, 12.0, 1079.0, sl, st, sw, sh));
        assert!(!cursor_in_edge_zone(&EdgeDock::Left, 13.0, 540.0, sl, st, sw, sh));
        assert!(!cursor_in_edge_zone(&EdgeDock::Left, 2.0, 1081.0, sl, st, sw, sh)); // 出屏
        // 右缘热区：x>=1908
        assert!(cursor_in_edge_zone(&EdgeDock::Right, 1915.0, 540.0, sl, st, sw, sh));
        assert!(!cursor_in_edge_zone(&EdgeDock::Right, 1907.0, 540.0, sl, st, sw, sh));
        // 上缘热区：y<=12
        assert!(cursor_in_edge_zone(&EdgeDock::Top, 960.0, 5.0, sl, st, sw, sh));
        assert!(!cursor_in_edge_zone(&EdgeDock::Top, 960.0, 13.0, sl, st, sw, sh));
        // 底缘热区：y>=1068
        assert!(cursor_in_edge_zone(&EdgeDock::Bottom, 960.0, 1075.0, sl, st, sw, sh));
        assert!(!cursor_in_edge_zone(&EdgeDock::Bottom, 960.0, 1067.0, sl, st, sw, sh));
        // 副屏偏移：热区跟随屏几何（sl=1920）
        let (sl2, st2, sw2, sh2) = (1920.0, 0.0, 1920.0, 1080.0);
        assert!(cursor_in_edge_zone(&EdgeDock::Left, 1925.0, 540.0, sl2, st2, sw2, sh2));
        assert!(!cursor_in_edge_zone(&EdgeDock::Left, 1935.0, 540.0, sl2, st2, sw2, sh2));
        // 未停靠永不触发
        assert!(!cursor_in_edge_zone(&EdgeDock::None, 0.0, 0.0, sl, st, sw, sh));
    }
}
