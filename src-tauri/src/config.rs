//! 应用配置：分类规则、排除规则、收纳盒几何信息等。
//! 持久化到 `%APPDATA%\com.puredesk.app\config.json`。

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const APP_ID: &str = "com.puredesk.app";
/// 桌面上的收纳根目录名（未自定义存储位置时使用）
pub const DEFAULT_STORAGE_DIR_NAME: &str = "纯净桌面";
/// 兜底收纳盒（inbox）的默认子目录名
pub const DEFAULT_INBOX_FOLDER: &str = "收纳月台";
/// 改名前的收纳根目录名（一次性迁移用）
pub const LEGACY_STORAGE_DIR_NAME: &str = "桌面整理";
/// 改名前的兜底盒目录名（一次性迁移用）
pub const LEGACY_INBOX_FOLDER: &str = "收纳盒";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Category {
    pub id: String,
    pub name: String,
    /// 盒子对应的子文件夹名（位于存储根目录下）
    pub folder: String,
    pub color: String,
    pub exts: Vec<String>,
    /// 是否收纳文件夹（match_dir 时忽略 exts）
    pub match_dir: bool,
    /// 兜底分类（未匹配任何规则且为文件时归入此类）
    pub is_other: bool,
    pub enabled: bool,
    /// 是否在桌面显示收纳盒窗口
    pub show_box: bool,
    /// 用户自定义盒：不参与自动分类，纯手动策展（拖拽/移入）
    #[serde(default)]
    pub custom: bool,
    /// 内置预设分类（不可删除；用户创建的盒子一律可删）
    #[serde(default)]
    pub built_in: bool,
}

impl Category {
    #[allow(clippy::too_many_arguments)]
    fn new(
        id: &str,
        name: &str,
        folder: &str,
        color: &str,
        exts: &[&str],
        match_dir: bool,
        is_other: bool,
        show_box: bool,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            folder: folder.into(),
            color: color.into(),
            exts: exts.iter().map(|s| s.to_string()).collect(),
            match_dir,
            is_other,
            enabled: true,
            show_box,
            custom: false,
            built_in: true,
        }
    }

    /// 用户自定义盒：无后缀规则，不参与自动归类
    pub fn new_custom(id: &str, name: &str, folder: &str, color: &str) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            folder: folder.into(),
            color: color.into(),
            exts: vec![],
            match_dir: false,
            is_other: false,
            enabled: true,
            show_box: true,
            custom: true,
            built_in: false,
        }
    }

    /// 精确匹配（不含兜底分类）
    pub fn matches(&self, is_dir: bool, ext: &str) -> bool {
        if self.match_dir {
            return is_dir;
        }
        !self.is_other && !is_dir && self.exts.iter().any(|e| e.eq_ignore_ascii_case(ext))
    }

    /// 兜底匹配（收编一切未匹配项，含文件夹——单盒模型的基础）
    pub fn matches_other(&self, _is_dir: bool) -> bool {
        self.is_other
    }
}

/// 月台（屏幕顶部的常驻状态胶囊）配置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct DeckCfg {
    pub enabled: bool,
    /// 胶囊左上角（逻辑像素）；0,0 表示未定位，窗口创建时按主屏顶部居中计算
    pub x: f64,
    pub y: f64,
    /// 主题主色（如 "#FCF4E8"）；None=使用默认月光靛蓝
    #[serde(default)]
    pub accent: Option<String>,
    /// 主题副色（如 "#608478"，用于徽章/渐变）；None=默认
    #[serde(default)]
    pub accent2: Option<String>,
    /// 月台整体透明度（0.2..1.0）；1=不透明，老配置缺省视为 1.0
    #[serde(default = "deck_opacity_default")]
    pub opacity: f64,
    /// 点击穿透：鼠标事件穿过月台落到下层窗口（岛仔「鼠标穿透」）；缺省关
    #[serde(default)]
    pub passthrough: bool,
    /// 截屏/录屏隐藏（`SetWindowDisplayAffinity`，岛仔同款）；缺省关
    #[serde(default)]
    pub capture_hidden: bool,
    /// 多屏跟随：光标在另一屏停留 ~0.45s 时月台换屏（岛仔 dwell 跟随）；缺省关
    #[serde(default)]
    pub follow_display: bool,
    /// 点击展开：悬停不自动展开，点击月台才展开面板（缺省关=悬停展开）
    #[serde(default)]
    pub click_expand: bool,
    /// 边缘停靠：none=不停靠（现状），left/right/top=月台隐藏到该屏边缘，
    /// 鼠标移到边缘时自动滑出；缺省 none
    #[serde(default)]
    pub edge_dock: EdgeDock,
    /// 穿透开启时使用的更低透明度（缺省 0.4，让月台呈「幽灵浮层」观感）；
    /// 穿透关闭时仍用 opacity 字段
    #[serde(default = "deck_passthrough_opacity_default")]
    pub passthrough_opacity: f64,
}

/// 月台边缘停靠边（序列化值：none/left/right/top）
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum EdgeDock {
    None,
    Left,
    Right,
    Top,
    /// 底部：月台停靠在屏幕底边（任务栏上方），鼠标移到底边时滑出
    Bottom,
}

impl Default for EdgeDock {
    fn default() -> Self {
        Self::None
    }
}

fn deck_opacity_default() -> f64 {
    1.0
}

fn deck_passthrough_opacity_default() -> f64 {
    0.4
}

impl Default for DeckCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            x: 0.0,
            y: 0.0,
            accent: None,
            accent2: None,
            opacity: 1.0,
            passthrough: false,
            capture_hidden: false,
            follow_display: false,
            click_expand: false,
            edge_dock: EdgeDock::None,
            passthrough_opacity: 0.4,
        }
    }
}

/// 收纳盒窗口的几何与显示状态（逻辑像素）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BoxCfg {
    pub id: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub collapsed: bool,
    pub visible: bool,
}

impl Default for BoxCfg {
    fn default() -> Self {
        Self {
            id: String::new(),
            x: 120.0,
            y: 120.0,
            w: 232.0,
            h: 304.0,
            collapsed: false,
            visible: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    /// 收纳存储根目录；None 表示 桌面\纯净桌面
    pub storage_root: Option<String>,
    pub auto_organize: bool,
    pub organize_public_desktop: bool,
    /// 主面板关闭按钮行为：minimize=缩到托盘，exit=结束进程
    pub close_action: String,
    /// 隐藏桌面上的收纳文件夹（一键整理后桌面真正干净）。
    /// 默认 false：关软件后收纳区仍需直接可用；退出时后端也会自动恢复可见
    #[serde(default)]
    pub hide_storage_folder: bool,
    /// 单盒模型迁移标记（v0.2.1：默认只显示一个「收纳盒」）
    #[serde(default)]
    pub migrated_single_box: bool,
    /// 收纳盒图标基准大小（px）；None=默认 30。前端据此设置 CSS 变量 --icon
    #[serde(default)]
    pub icon_size: Option<u32>,
    /// 收纳目录改名迁移完成标记（桌面整理→纯净桌面、收纳盒→收纳月台，v0.4 一次性）
    #[serde(default)]
    pub migrated_storage_rename: bool,
    /// 月台（屏幕顶部的常驻状态胶囊）；默认启用
    #[serde(default)]
    pub deck: DeckCfg,
    pub categories: Vec<Category>,
    /// 排除规则（支持 * 与 ? 通配，匹配文件名，不区分大小写）
    pub excludes: Vec<String>,
    pub boxes: Vec<BoxCfg>,
}

/// 默认排除规则：系统文件 + 常见"正在下载"的半成品扩展名
pub const DEFAULT_EXCLUDES: [&str; 8] = [
    "desktop.ini",
    "Thumbs.db",
    ".DS_Store",
    "~$*",
    "*.tmp",
    "*.crdownload",
    "*.part",
    "*.download",
];

impl Default for Config {
    fn default() -> Self {
        Self {
            storage_root: None,
            // 默认关闭：避免首次使用就自动搬动全部桌面文件；主面板有醒目开关
            auto_organize: false,
            organize_public_desktop: false,
            close_action: "minimize".to_string(),
            // 默认保持收纳区可见：关软件后桌面快捷方式仍可直接使用（退出时后端兜底恢复可见）
            hide_storage_folder: false,
            migrated_single_box: true,
            // 收纳目录改名迁移（桌面整理→纯净桌面、收纳盒→收纳月台）：
            // 默认 false，load() 后老配置/新配置均为 false → 启动时执行一次迁移并置 true
            migrated_storage_rename: false,
            icon_size: None,
            deck: DeckCfg::default(),
            // 单盒模型：只显示一个兜底「收纳盒」，预设规则保留但默认停用。
            // 内置预设（含收纳盒）标记 built_in=true → 不可删除（防误删）；
            // 用户新建盒子一律 built_in=false → 可删除（文件自动还原到桌面）。
            categories: {
                let mut cats = default_categories();
                for c in cats.iter_mut() {
                    c.enabled = false;
                    c.show_box = false;
                }
                let mut inbox = Category::new_custom("inbox", DEFAULT_INBOX_FOLDER, DEFAULT_INBOX_FOLDER, "#608478");
                inbox.is_other = true;
                inbox.built_in = true; // 兜底盒视为内置，不可删（可停用/隐藏）
                cats.insert(0, inbox);
                cats
            },
            excludes: DEFAULT_EXCLUDES
                .iter()
                .map(|s| s.to_string())
                .collect(),
            boxes: Vec::new(),
        }
    }
}

pub fn default_categories() -> Vec<Category> {
    vec![
        Category::new("apps", "应用", "应用", "#608478", &["lnk", "exe", "url", "msi", "bat", "cmd", "scr", "appref-ms"], false, false, true),
        Category::new("docs", "文档", "文档", "#608478", &["doc", "docx", "pdf", "txt", "md", "xls", "xlsx", "ppt", "pptx", "csv", "wps", "et", "dps", "rtf", "odt", "ods", "odp", "xmind", "epub", "mobi", "chm", "log", "json", "xml"], false, false, true),
        Category::new("images", "图片", "图片", "#f5a623", &["png", "jpg", "jpeg", "gif", "bmp", "webp", "svg", "ico", "tif", "tiff", "psd", "ai", "heic", "heif", "raw", "avif", "cr2", "nef"], false, false, true),
        Category::new("videos", "视频", "视频", "#F26B50", &["mp4", "mkv", "avi", "mov", "wmv", "flv", "rmvb", "m4v", "webm", "mpg", "mpeg", "3gp", "ts", "vob"], false, false, true),
        Category::new("audio", "音频", "音频", "#a86bff", &["mp3", "wav", "flac", "aac", "ogg", "m4a", "wma", "ape", "mid", "opus"], false, false, true),
        Category::new("archives", "压缩包", "压缩包", "#F26B50", &["zip", "rar", "7z", "tar", "gz", "bz2", "xz", "iso", "cab", "jar", "gho", "zst", "lz4"], false, false, true),
        Category::new("folders", "文件夹", "文件夹", "#00b8d9", &[], true, false, true),
        Category::new("others", "其他", "其他", "#8a97a6", &[], false, true, true),
    ]
}

/// 实测配置文件/目录可写，而非只检查目录是否已存在。
/// Low-IL 在 No-Write-Up 策略下可以读取 Medium 目录，但无法向其中写文件。
fn probe_config_file(path: &Path) -> bool {
    if let Some(dir) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        if std::fs::create_dir_all(dir).is_err() {
            return false;
        }
    }
    if path.exists() {
        // append 不改写原文件，仅验证 Low-IL 是否能打开既有配置。
        return std::fs::OpenOptions::new()
            .write(true)
            .append(true)
            .open(path)
            .is_ok();
    }
    let name = path
        .file_name()
        .unwrap_or_else(|| std::ffi::OsStr::new("config"))
        .to_string_lossy();
    let probe = path.with_file_name(format!(".{name}.write-probe-{}", std::process::id()));
    match std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn exe_config_fallback() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()?
        .parent()
        .map(|dir| dir.join("puredesk-config.json"))
}

pub fn config_path() -> PathBuf {
    static RESOLVED: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    RESOLVED
        .get_or_init(|| {
            // 便携模式：PUREDESK_CONFIG 可指定配置文件路径；仍需实测可写。
            let explicit = std::env::var("PUREDESK_CONFIG")
                .ok()
                .map(|p| PathBuf::from(p.trim()))
                .filter(|p| !p.as_os_str().is_empty());
            let base = std::env::var("APPDATA")
                .map(PathBuf::from)
                .ok()
                .or_else(dirs::config_dir)
                .unwrap_or_else(|| PathBuf::from("."));
            let primary = base.join(APP_ID).join("config.json");
            let preferred = explicit.clone().unwrap_or_else(|| primary.clone());
            let low_il = crate::winutil::is_low_integrity(
                crate::winutil::current_integrity_level(),
            );

            if let Some(p) = explicit {
                if probe_config_file(&p) {
                    crate::logging::log_line(&format!("config path (portable): {}", p.display()));
                    return p;
                }
                crate::logging::log_line(&format!(
                    "config path (portable) not writable: {}; using exe fallback",
                    p.display()
                ));
            } else {
                let primary_writable = probe_config_file(&primary);
                if !low_il && primary_writable {
                    crate::logging::log_line(&format!("config path (AppData): {}", primary.display()));
                    return primary;
                }
                if low_il {
                    crate::logging::log_line(&format!(
                        "Low-IL config: AppData is not writable ({}), using exe fallback",
                        primary.display()
                    ));
                } else {
                    crate::logging::log_line(&format!(
                        "config path (AppData) not writable: {}; using exe fallback",
                        primary.display()
                    ));
                }
            }

            // exe 同目录在 Low-IL 源码树中可写；首次降级时迁移旧配置，避免重置用户设置。
            if let Some(fallback) = exe_config_fallback() {
                if probe_config_file(&fallback) {
                    if preferred.exists() && !fallback.exists() {
                        match std::fs::copy(&preferred, &fallback) {
                            Ok(_) => crate::logging::log_line(&format!(
                                "config fallback migrated existing settings from {}",
                                preferred.display()
                            )),
                            Err(e) => crate::logging::log_line(&format!(
                                "config fallback migration failed from {}: {e}",
                                preferred.display()
                            )),
                        }
                    }
                    crate::logging::log_line(&format!(
                        "config path (exe fallback): {}",
                        fallback.display()
                    ));
                    return fallback;
                }
            }

            // 最后仍保留首选路径，save 会带路径返回明确错误。
            if probe_config_file(&preferred) {
                crate::logging::log_line(&format!("config path (writable): {}", preferred.display()));
            }
            preferred
        })
        .clone()
}

/// 把配置 JSON 文本解析为 Config（含改名前旧键的兼容映射）
pub fn from_json(s: &str) -> Config {
    // 兼容改名前的配置键：月台早期版本叫 "island"，读入时自动映射为 "deck"
    let mut root: serde_json::Value = serde_json::from_str(s).unwrap_or(serde_json::Value::Null);
    if let Some(obj) = root.as_object_mut() {
        if !obj.contains_key("deck") {
            if let Some(v) = obj.remove("island") {
                obj.insert("deck".to_string(), v);
            }
        } else {
            obj.remove("island");
        }
    }
    serde_json::from_value(root).unwrap_or_default()
}

pub fn load() -> Config {
    let path = config_path();
    match std::fs::read_to_string(&path) {
        Ok(s) => {
            let mut cfg = from_json(&s);
            // 合并新增的默认排除项（老配置升级时自动获得新规则）
            for d in DEFAULT_EXCLUDES {
                if !cfg.excludes.iter().any(|e| e.eq_ignore_ascii_case(d)) {
                    cfg.excludes.push(d.to_string());
                }
            }
            // 关闭行为只允许两个值
            if cfg.close_action != "exit" {
                cfg.close_action = "minimize".to_string();
            }
            // 老配置缺 built_in 标记：按 id 补齐。
            // 内置预设（默认分类）与「收纳盒」（v0.2.1 单盒模型）视为不可删；
            // 自定义盒（custom- 前缀或任意其他 id）可删。
            let presets: &[&str] = &[
                "inbox", "apps", "docs", "images", "videos", "audio", "archives", "folders",
                "others",
            ];
            for c in &mut cfg.categories {
                c.built_in = presets.contains(&c.id.as_str());
            }
            cfg
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
        Err(e) => {
            crate::logging::log_line(&format!(
                "config load failed: {} ({e})",
                path.display()
            ));
            Config::default()
        }
    }
}

pub fn save(cfg: &Config) -> Result<(), String> {
    let p = config_path();
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("create config directory {}: {e}", dir.display()))?;
    }
    let s = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    std::fs::write(&p, s).map_err(|e| format!("write config {}: {e}", p.display()))
}

/// 清理文件夹名中的非法字符（Windows 文件名限制）
pub fn sanitize_folder_name(name: &str) -> String {
    let cleaned: String = name
        .trim()
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if trimmed.is_empty() {
        "_".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config_roundtrip() {
        let cfg = Config::default();
        let s = serde_json::to_string(&cfg).unwrap();
        let back: Config = serde_json::from_str(&s).unwrap();
        assert_eq!(back.categories.len(), cfg.categories.len());
        assert_eq!(back.categories[0].id, "inbox"); // 单盒模型：兜底收纳盒在前
    }

    #[test]
    fn test_old_config_missing_fields_get_defaults() {
        let s = r#"{"autoOrganize": false}"#;
        let cfg: Config = serde_json::from_str(s).unwrap();
        assert!(!cfg.auto_organize);
        assert_eq!(cfg.categories.len(), 9); // inbox + 8 预设
        // 老配置缺 deck 字段 → 默认启用月台
        assert!(cfg.deck.enabled);
    }

    #[test]
    fn test_deck_cfg_roundtrip() {
        let cfg = Config {
            deck: DeckCfg { enabled: false, x: 123.5, y: 8.0, ..Default::default() },
            ..Default::default()
        };
        let s = serde_json::to_string(&cfg).unwrap();
        assert!(s.contains(r#""x":123.5,"y":8.0"#));
        assert!(s.contains(r#""opacity":1.0"#));
        let back: Config = serde_json::from_str(&s).unwrap();
        assert_eq!(back.deck, cfg.deck);
    }

    #[test]
    fn test_old_island_key_maps_to_deck() {
        // 老配置里写的是 "island"（改名前的字段名）：解析时自动映射到 deck
        let cfg = from_json(r#"{"island":{"enabled":true,"x":5.0,"y":2.0}}"#);
        assert!(cfg.deck.enabled && cfg.deck.x == 5.0, "老 island 键应映射到 deck");
        // 新键优先于旧键（旧键被忽略）
        let cfg2 = from_json(r#"{"deck":{"enabled":false,"x":9.0,"y":1.0},"island":{"enabled":true,"x":5.0,"y":2.0}}"#);
        assert!(!cfg2.deck.enabled && cfg2.deck.x == 9.0, "deck 键应优先");
    }

    #[test]
    fn test_probe_existing_config_preserves_content() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let original = r#"{"deck":{"enabled":true}}"#;
        std::fs::write(&path, original).unwrap();
        assert!(probe_config_file(&path));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), original);
    }

    #[test]
    fn test_probe_new_config_cleans_probe_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("config.json");
        assert!(probe_config_file(&path));
        assert!(!path.exists());
        assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 0);
    }

    #[test]
    fn test_sanitize() {
        assert_eq!(sanitize_folder_name("a/b:c"), "a_b_c");
        assert_eq!(sanitize_folder_name("  .. "), "_");
        assert_eq!(sanitize_folder_name("文档"), "文档");
        // 尾部点号会被 Windows 拒绝，须修剪
        assert_eq!(sanitize_folder_name("report."), "report");
        assert_eq!(sanitize_folder_name("a.."), "a");
    }
}
