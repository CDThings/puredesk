// 后端命令的类型化封装
import { invoke } from "@tauri-apps/api/core";

export interface Category {
  id: string;
  name: string;
  folder: string;
  color: string;
  exts: string[];
  matchDir: boolean;
  isOther: boolean;
  enabled: boolean;
  showBox: boolean;
  custom: boolean;
  /** 内置预设分类（不可删除）；缺省 false 视为用户盒子 */
  builtIn?: boolean;
}

export interface BoxCfg {
  id: string;
  x: number;
  y: number;
  w: number;
  h: number;
  collapsed: boolean;
  visible: boolean;
}

/** 月台（屏幕顶部的常驻状态胶囊）配置 */
export interface DeckCfg {
  enabled: boolean;
  /** 胶囊左上角（逻辑像素）；0,0 表示未定位，由后端按主屏顶部居中计算 */
  x: number;
  y: number;
  /** 主题主色（如 "#4f6fd0"）；null=默认月光靛蓝 */
  accent?: string | null;
  /** 主题副色（如 "#2ea9c7"）；null=默认 */
  accent2?: string | null;
  /** 月台整体透明度 0.2..1.0；缺省=1.0（不透明） */
  opacity?: number;
  /** 点击穿透：鼠标事件穿过月台落到下层窗口（岛仔「鼠标穿透」）；缺省关 */
  passthrough?: boolean;
  /** 截屏/录屏隐藏（SetWindowDisplayAffinity，岛仔同款）；缺省关 */
  captureHidden?: boolean;
  /** 多屏跟随：光标在另一屏停留 ~450ms 时月台换屏（岛仔 dwell）；缺省关 */
  followDisplay?: boolean;
  /** 点击展开：悬停不自动展开，点击月台才展开面板；缺省关（=悬停展开） */
  clickExpand?: boolean;
  /** 边缘停靠：none/left/right/top/bottom；月台隐藏到该屏边缘，鼠标移到边缘时自动滑出；缺省 none */
  edgeDock?: "none" | "left" | "right" | "top" | "bottom";
  /** 穿透开启时使用的更低透明度（缺省 0.4，「幽灵浮层」观感）；穿透关闭时仍用 opacity */
  passthroughOpacity?: number;
}

export interface Config {
  storageRoot: string | null;
  autoOrganize: boolean;
  organizePublicDesktop: boolean;
  closeAction: "minimize" | "exit";
  hideStorageFolder: boolean;
  /** 收纳盒图标基准大小（px）；缺省=30 */
  iconSize?: number | null;
  /** 月台（屏幕顶部的常驻状态胶囊）；老配置里的 island 键已做兼容映射 */
  deck: DeckCfg;
  categories: Category[];
  excludes: string[];
  boxes: BoxCfg[];
}

export interface DesktopItem {
  name: string;
  path: string;
  isDir: boolean;
  ext: string;
  category: string | null;
  size: number;
  mtimeMs: number;
  public: boolean;
}

export interface BoxSnapshot {
  id: string;
  name: string;
  folder: string;
  color: string;
  count: number;
  items: DesktopItem[];
  custom: boolean;
  builtIn?: boolean;
}

export interface ScanPayload {
  items: DesktopItem[];
  boxes: BoxSnapshot[];
  storageRoot: string;
  desktopDir: string;
}

export interface OrganizeReport {
  moved: { from: string; to: string; category: string }[];
  failed: { path: string; error: string }[];
  skipped: number;
}

export interface ProxyAudit {
  status: "absent" | "reachable" | "unreachable" | "unsupported-scheme";
  url?: string;
  source?: string;
  scheme?: string;
}

export interface RuntimeInfo {
  integrity: string;
  lowIntegrity: boolean;
  desktopDir: string;
  desktopRedirected: boolean;
  webviewDirPrimary: boolean;
  proxyAudit: ProxyAudit;
}

export const api = {
  scan: () => invoke<ScanPayload>("scan_desktop"),
  runtimeInfo: () => invoke<RuntimeInfo>("get_runtime_info"),
  organize: () => invoke<OrganizeReport>("organize_desktop"),
  organizeCategory: (boxId: string) =>
    invoke<OrganizeReport>("organize_category", { boxId }),
  deleteToTrash: (paths: string[]) =>
    invoke<OrganizeReport>("delete_to_trash", { paths }),
  renameItem: (path: string, newName: string) =>
    invoke<string>("rename_item", { path, newName }),
  organizePaths: (paths: string[], boxId: string) =>
    invoke<OrganizeReport>("organize_paths", { paths, boxId }),
  /** 月台拖入即收纳：桌面文件按分类归位，未命中兜底进 boxId（默认 inbox） */
  deckDropOrganize: (paths: string[], boxId?: string) =>
    invoke<OrganizeReport>("deck_drop_organize", { paths, boxId: boxId ?? null }),
  restore: (paths: string[]) => invoke<OrganizeReport>("restore_paths", { paths }),
  /** 一键还原全部：所有启用盒子的内容回到桌面根 */
  restoreAll: () => invoke<OrganizeReport>("restore_all"),
  /** 撤销最近一次收纳批次（反向搬回原位） */
  undoLastOrganize: () => invoke<OrganizeReport>("undo_last_organize"),
  open: (path: string) => invoke<void>("open_path", { path }),
  reveal: (path: string) => invoke<void>("reveal_path", { path }),
  icons: (paths: string[]) =>
    invoke<Record<string, string | null>>("get_icons", { paths }),
  logEvent: (message: string) => invoke<void>("log_event", { message }),
  getConfig: () => invoke<Config>("get_config"),
  saveConfig: (config: Config) => invoke<void>("save_config", { config }),
  createBox: (name: string, exts: string[], autoCollect: boolean) =>
    invoke<Category>("create_box", { name, exts, autoCollect }),
  deleteBox: (id: string) => invoke<OrganizeReport>("delete_box", { id }),
  /** 显示主面板（月台/托盘「编辑」入口） */
  showMainPanel: () => invoke<void>("show_main_panel"),
  /** 全局收纳图标基准大小（px）；0=重置默认 */
  setBoxIconSize: (size: number) => invoke<void>("set_box_icon_size", { size }),
  setAutostart: (enable: boolean) => invoke<void>("set_autostart", { enable }),
  getAutostart: () => invoke<boolean>("get_autostart"),
  /** 展开/收起月台（悬停驱动；后端幂等） */
  deckExpand: (expanded: boolean) => invoke<void>("deck_expand", { expanded }),
  /** 显示/隐藏月台（设置页与托盘共用） */
  setDeckVisible: (visible: boolean) => invoke<void>("set_deck_visible", { visible }),
  /** 月台外观：主色/副色/透明度/位置（落盘 + 已有窗口即时重定位） */
  setDeckAppearance: (o: { accent?: string; accent2?: string; opacity: number; x: number; y: number }) =>
    invoke<void>("set_deck_appearance", { accent: o.accent ?? null, accent2: o.accent2 ?? null, opacity: o.opacity, x: o.x, y: o.y }),
  /** 月台行为开关（吸纳岛仔 C/D）：部分更新——传 undefined 的项保持当前值。
   *  穿透/截屏隐藏/多屏跟随/点击展开/边缘停靠/穿透透明度。落盘 + 即时应用。 */
  setDeckBehavior: (o: {
    passthrough?: boolean;
    captureHidden?: boolean;
    followDisplay?: boolean;
    clickExpand?: boolean;
    edgeDock?: "none" | "left" | "right" | "top" | "bottom";
    passthroughOpacity?: number;
  }) =>
    invoke<void>("set_deck_behavior", {
      passthrough: o.passthrough ?? null,
      captureHidden: o.captureHidden ?? null,
      followDisplay: o.followDisplay ?? null,
      clickExpand: o.clickExpand ?? null,
      edgeDock: o.edgeDock ?? null,
      passthroughOpacity: o.passthroughOpacity ?? null,
    }),
  hideMain: () => invoke<void>("hide_main"),
  quit: () => invoke<void>("quit_app"),
};
