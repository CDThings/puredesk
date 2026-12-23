// 月台：屏幕顶部的常驻收纳岛（吸纳 xiaotang-daozai「岛仔」的交互模型）。
// 平时收起只显示计数，鼠标靠近向下展开三个页面：
//   0=收纳架（拖入即收纳的文件卡片架） 1=待整理+快捷操作 2=盒子分类列表
// 把文件直接拖到月台上即自动归位收纳（后端 OLE IDropTarget 执行搬移）；
// 图钉可保持展开，方便连续拖放批量整理；全屏应用在前台时后端自动让位。
// 数据来自 scan-changed/boxes-changed 全量刷新。
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api } from "../api";
import type { DesktopItem, OrganizeReport, ScanPayload } from "../api";
import { openMenu } from "../menu";
import { esc, extBadge, fmtTime, svg } from "../util";

let scan: ScanPayload | null = null;
let expanded = false;
let page = 0; // 0=收纳架 / 1=待整理+操作 / 2=盒子分类
let shelfCat = "inbox"; // 收纳架当前展示的分类
let pinned = false;
let lastSig = "";
let collapseTimer = 0;
let activityTimer = 0;
let icons: Record<string, string | null> = {};
const SHELF_COLS = 5; // 每行卡片数（岛仔置物架同款 5 卡可视）

export function initDeck(): void {
  const app = document.getElementById("app")!;
  app.innerHTML = `
    <div class="deck" id="deck">
      <div class="deck-pill" id="deck-pill" title="月台 · 拖入文件即收纳 · 点击打开主面板">
        <span class="deck-moon">${svg.moon}</span>
        <span class="deck-label">月台</span>
        <span class="deck-stored" id="deck-stored">…</span>
        <span class="deck-badge" id="deck-pending" hidden>0</span>
        <span class="deck-ok" id="deck-ok" hidden>${svg.check}</span>
        <button class="deck-grip" id="deck-grip" title="拖动调整月台的位置">${svg.grip}</button>
        <span class="deck-activity" id="deck-activity" hidden></span>
      </div>
      <div class="deck-panel" id="deck-panel" hidden>
        <div class="deck-pages">
          <div class="deck-page active" id="deck-page-shelf">
            <div class="deck-page-head">收纳架 <em id="shelf-cat-name"></em></div>
            <div class="shelf-cats" id="shelf-cats"></div>
            <div class="deck-shelf" id="deck-shelf"></div>
          </div>
          <div class="deck-page" id="deck-page-todo">
            <div class="deck-todo-title" id="deck-todo-title">待整理</div>
            <div class="deck-todo" id="deck-todo"></div>
            <div class="deck-actions">
              <button id="deck-organize" title="把桌面待整理文件按分类归位">${svg.inbox}<span>整理</span></button>
              <button id="deck-undo" title="撤销最近一次收纳批次">${svg.undo}<span>撤销</span></button>
              <button id="deck-restore" title="收纳区全部还原到桌面">${svg.close}<span>还原</span></button>
              <button id="deck-open" title="打开收纳文件夹">${svg.folder}<span>收纳夹</span></button>
            </div>
          </div>
          <div class="deck-page" id="deck-page-cats">
            <div class="deck-page-head">收纳盒</div>
            <div class="deck-cats" id="deck-cats"></div>
          </div>
        </div>
        <div class="deck-panel-foot">
          <span class="deck-dots" id="deck-dots" title="滚轮翻页"><i class="on"></i><i></i><i></i></span>
          <span class="deck-behavior" id="deck-behavior">
            <button class="deck-bhv" id="bhv-passthrough" title="鼠标穿透：点击事件穿过月台落到下层（开启后月台点不到，用 Ctrl+Alt+P 切回）">穿透</button>
            <button class="deck-bhv" id="bhv-capture" title="截屏/录屏隐藏：月台不出现在系统截屏/录屏画面中">隐屏</button>
            <button class="deck-bhv" id="bhv-follow" title="多屏跟随：光标在另一屏停留 ~0.45s，月台自动平移过去">跟随</button>
          </span>
          <button class="deck-pin" id="deck-pin" title="钉住面板（移开鼠标也不收起，方便连续拖放）">${svg.pin}</button>
        </div>
      </div>
      <div class="deck-mask" id="deck-mask">松开以收纳</div>
      <div class="deck-toast" id="deck-toast"></div>
    </div>`;

  // 收纳架默认展示第一个启用的盒子（通常 inbox）
  void api.scan().then((s) => {
    scan = s;
    if (s.boxes.length && !s.boxes.some((b) => b.id === shelfCat)) shelfCat = s.boxes[0].id;
    void refresh();
  }).catch(() => {});

  // 月台外观：按 config 套用主色/副色/透明度（重启后恢复用户设置）
  void api.getConfig().then((cfg) => {
    const d = document.getElementById("deck")!;
    if (cfg.deck.accent) d.style.setProperty("--moonaccent", cfg.deck.accent);
    if (cfg.deck.accent2) d.style.setProperty("--moonaccent2", cfg.deck.accent2);
    const op = cfg.deck.opacity ?? 1;
    d.style.setProperty("--deck-opacity", String(op));
  }).catch(() => {});

  bind();
  void listen("scan-changed", () => void debouncedRefresh());
  void listen("boxes-changed", () => void debouncedRefresh());
  void listen("organize-report", (e) => onReport(e.payload as OrganizeReport));
}

let timer = 0;
function debouncedRefresh(): void {
  clearTimeout(timer);
  timer = window.setTimeout(() => void refresh(), 200);
}

async function refresh(): Promise<void> {
  try {
    scan = await api.scan();
    // 收纳架当前分类被删/停用时切回第一个盒子
    if (scan.boxes.length && !scan.boxes.some((b) => b.id === shelfCat)) {
      shelfCat = scan.boxes[0].id;
    }
  } catch {
    return;
  }
  render();
  void loadIcons();
}

async function loadIcons(): Promise<void> {
  if (!scan) return;
  const box = scan.boxes.find((b) => b.id === shelfCat);
  if (!box || !box.items.length) return;
  try {
    const got = await api.icons(box.items.map((i) => i.path).slice(0, 100));
    icons = { ...icons, ...got };
    renderPanel();
  } catch {
    /* 保持徽章兜底 */
  }
}

function bind(): void {
  const root = document.getElementById("deck")!;
  const pill = document.getElementById("deck-pill")!;
  const panel = document.getElementById("deck-panel")!;

  // 悬停展开（"靠近即展开"）：窗口由后端 resize，顶边与中心 x 锚定不动。
  // mouseenter 先取消待执行的收起，防止 resize 边缘竞态造成闪烁。
  pill.addEventListener("mouseenter", () => void setExpanded(true));
  pill.addEventListener("click", () => void api.showMainPanel().catch(() => {}));
  root.addEventListener("mouseleave", scheduleCollapse);
  // 点击别处/窗口失焦时收起（双保险；钉住时不收起）
  window.addEventListener("blur", scheduleCollapse);

  // 拖动调整月台位置（窗口 Moved 事件后端持久化 x/y，重启沿用）
  const grip = document.getElementById("deck-grip")!;
  grip.addEventListener("mousedown", (e) => {
    e.preventDefault();
    void getCurrentWebviewWindow().startDragging().catch(() => {});
  });
  grip.addEventListener("click", (e) => e.stopPropagation()); // 别触发开主面板

  // 面板点击委托
  panel.addEventListener("click", (e) => {
    const el = e.target as HTMLElement;
    const chip = el.closest<HTMLElement>(".shelf-cat");
    if (chip?.dataset.id) {
      shelfCat = chip.dataset.id;
      renderPanel();
      void loadIcons();
      return;
    }
    const card = el.closest<HTMLElement>(".shelf-item");
    if (card?.dataset.path && e.detail === 2) {
      void api.open(card.dataset.path).catch(() => {});
      return;
    }
    if (el.id === "deck-pin" || el.closest("#deck-pin")) togglePin();
    const cat = el.closest<HTMLElement>(".deck-cat");
    if (cat?.dataset.id) {
      // 分类列表点击 → 切到收纳架查看该盒内容
      shelfCat = cat.dataset.id;
      setPage(0);
    }
    const todo = el.closest<HTMLElement>(".deck-todo-item");
    if (todo?.dataset.path) {
      void api.organizePaths([todo.dataset.path], todo.dataset.cat ?? "inbox").catch(() => {});
    }
  });
  // 收纳架卡片右键菜单（事件委托，重渲染不影响）
  panel.addEventListener("contextmenu", (e) => {
    const card = (e.target as HTMLElement).closest<HTMLElement>(".shelf-item");
    if (!card) return;
    e.preventDefault();
    shelfItemMenu(card.dataset.path!, e.clientX, e.clientY);
  });

  document.getElementById("deck-organize")!.addEventListener("click", () =>
    void api.organize().catch(() => {}),
  );
  document.getElementById("deck-undo")!.addEventListener("click", () =>
    void api.undoLastOrganize().catch(() => {}),
  );
  document.getElementById("deck-restore")!.addEventListener("click", () =>
    twoStageRestore(),
  );
  document.getElementById("deck-open")!.addEventListener("click", () => {
    if (scan) void api.open(scan.storageRoot).catch(() => {});
  });

  // 月台行为快切（吸纳岛仔 C/D）：穿透/截屏隐藏/多屏跟随 三枚小开关，
  // 直接在月台面板底部切换，即时生效 + 落盘；穿透开启后月台不可点，
  // 必须用全局 Ctrl+Alt+P 切回（按钮 tooltip 已注明）
  const bhvBtns: Array<[string, "passthrough" | "captureHidden" | "followDisplay"]> = [
    ["bhv-passthrough", "passthrough"],
    ["bhv-capture", "captureHidden"],
    ["bhv-follow", "followDisplay"],
  ];
  void api.getConfig().then((cfg) => {
    for (const [id, key] of bhvBtns) {
      const b = document.getElementById(id);
      if (!b) continue;
      b.classList.toggle("on", !!cfg.deck[key]);
      b.title =
        key === "passthrough"
          ? "鼠标穿透：点击事件穿过月台落到下层（开启后月台点不到，用 Ctrl+Alt+P 切回）"
          : key === "captureHidden"
            ? "截屏/录屏隐藏：月台不出现在系统截屏/录屏画面中"
            : "多屏跟随：光标在另一屏停留 ~0.45s，月台自动平移过去";
      b.addEventListener("click", async () => {
        const c = await api.getConfig().catch(() => null);
        if (!c) return;
        const next = !c.deck[key];
        await api
          .setDeckBehavior({
            passthrough: key === "passthrough" ? next : (c.deck.passthrough ?? false),
            captureHidden: key === "captureHidden" ? next : (c.deck.captureHidden ?? false),
            followDisplay: key === "followDisplay" ? next : (c.deck.followDisplay ?? false),
          })
          .catch(() => {});
        b.classList.toggle("on", next);
        showDeckToast(
          `${key === "passthrough" ? "鼠标穿透" : key === "captureHidden" ? "截屏隐藏" : "多屏跟随"} 已${next ? "开启" : "关闭"}${key === "passthrough" && next ? "（Ctrl+Alt+P 可切回）" : ""}`,
        );
      });
    }
  });

  // 滚轮翻页（三页：收纳架 / 待整理 / 盒子列表；可滚动区域内先滚动）
  panel.addEventListener("wheel", (e) => {
    const scroller = (page === 0 ? document.getElementById("deck-shelf") : document.getElementById("deck-todo"))!;
    const canScroll =
      scroller.scrollHeight > scroller.clientHeight + 2 &&
      ((e.deltaY > 0 && scroller.scrollTop + scroller.clientHeight < scroller.scrollHeight - 2) ||
        (e.deltaY < 0 && scroller.scrollTop > 0));
    if (!canScroll) {
      e.preventDefault();
      setPage(page + (e.deltaY > 0 ? 1 : -1));
    }
  }, { passive: false });

  // 拖入收纳：wry 原生拖放事件。enter/over 亮蒙层；drop 时取 paths 调
  // 后端 deck_drop_organize（桌面文件按分类归位、未命中兜底 inbox），
  // 结果复用 onReport 的动画 + toast + 刷新。
  const mask = document.getElementById("deck-mask")!;
  void getCurrentWebviewWindow().onDragDropEvent((ev) => {
    const p = ev.payload as { type: string; paths?: string[] };
    void api.logEvent(`deck drag: type=${p.type} paths=${(p.paths ?? []).length}`);
    if (p.type === "enter" || p.type === "over") {
      mask.classList.add("show");
    } else if (p.type === "drop") {
      mask.classList.remove("show");
      const paths = p.paths ?? [];
      if (paths.length) {
        api.deckDropOrganize(paths)
          .then((r) => {
            void api.logEvent(`deck drop organized moved=${r.moved.length} failed=${r.failed.length}`);
            onReport(r);
          })
          .catch((e) => {
            void api.logEvent(`deck drop invoke failed: ${String(e)}`);
            showDeckToast("收纳失败（详见日志）");
          });
      } else {
        void api.logEvent("deck drop: no paths in payload");
      }
    } else {
      mask.classList.remove("show"); // leave / 其它：撤下蒙层
    }
  });
}

/** 钉住：面板保持展开，移开鼠标/失焦都不收起 —— 连续拖放批量整理的工作台模式 */
function togglePin(): void {
  pinned = !pinned;
  const btn = document.getElementById("deck-pin")!;
  btn.classList.toggle("on", pinned);
  if (!pinned) scheduleCollapse();
}

function scheduleCollapse(): void {
  if (pinned) return;
  clearTimeout(collapseTimer);
  collapseTimer = window.setTimeout(() => void setExpanded(false), 150);
}

async function setExpanded(next: boolean): Promise<void> {
  if (next) clearTimeout(collapseTimer); // 悬停即取消收起
  if (expanded === next) return;
  expanded = next;
  try {
    await api.deckExpand(next);
  } catch {
    return; // 窗口可能已被关闭/隐藏
  }
  renderPanel();
}

function setPage(p: number): void {
  const n = Math.max(0, Math.min(2, p));
  if (n === page) return;
  page = n;
  document.getElementById("deck-page-shelf")!.classList.toggle("active", n === 0);
  document.getElementById("deck-page-todo")!.classList.toggle("active", n === 1);
  document.getElementById("deck-page-cats")!.classList.toggle("active", n === 2);
  document.querySelectorAll<HTMLElement>("#deck-dots i").forEach((d, i) =>
    d.classList.toggle("on", i === n),
  );
}

/** organize-report 到达：胶囊"活动"动画 + 结果反馈 + toast */
function onReport(r: OrganizeReport): void {
  const el = document.getElementById("deck-activity")!;
  const pill = document.getElementById("deck-pill")!;
  el.hidden = false;
  el.textContent = r.failed.length
    ? `已整理 ${r.moved.length} · ${r.failed.length} 项失败`
    : `已整理 ${r.moved.length} 个`;
  pill.classList.toggle("deck-warn", r.failed.length > 0);
  pill.classList.remove("deck-anim");
  void pill.offsetWidth; // 重启动画
  pill.classList.add("deck-anim");
  clearTimeout(activityTimer);
  activityTimer = window.setTimeout(() => {
    el.hidden = true;
    pill.classList.remove("deck-anim", "deck-warn");
  }, 2400);
  if (r.moved.length) {
    const skipNote = r.skipped ? ` · 跳过 ${r.skipped}` : "";
    showDeckToast(`已收纳 ${r.moved.length} 项${skipNote}${r.failed.length ? `，${r.failed.length} 项失败` : ""}`);
  }
  void refresh();
}

function render(): void {
  if (!scan) return;
  const stored = scan.boxes.reduce((a, b) => a + b.count, 0);
  const pending = scan.items.length;
  const sig =
    `${stored}|${pending}|` +
    scan.boxes.map((b) => `${b.id}:${b.count}`).join(",") +
    `|${scan.items.slice(0, 6).map((i) => i.path).join(",")}|${shelfCat}`;
  if (sig === lastSig) {
    renderPanel();
    return;
  }
  lastSig = sig;
  document.getElementById("deck-stored")!.textContent = `已收纳 ${stored}`;
  const badge = document.getElementById("deck-pending")!;
  const ok = document.getElementById("deck-ok")!;
  badge.hidden = pending === 0;
  badge.textContent = String(pending);
  ok.hidden = pending > 0;
  document.getElementById("deck-todo-title")!.textContent =
    pending > 0 ? `待整理 ${pending}` : "待整理";
  renderPanel();
}

function renderPanel(): void {
  if (!scan) return;
  const panel = document.getElementById("deck-panel")!;
  panel.hidden = !expanded;
  if (!expanded) return;

  // ── 收纳架页 ──
  const shelfBox = scan.boxes.find((b) => b.id === shelfCat);
  document.getElementById("shelf-cat-name")!.textContent =
    shelfBox ? `· ${shelfBox.name}` : "";
  document.getElementById("shelf-cats")!.innerHTML = scan.boxes
    .map(
      (b) =>
        `<button class="shelf-cat${b.id === shelfCat ? " on" : ""}" data-id="${esc(b.id)}" title="${esc(b.name)}"><i style="background:${esc(b.color)}"></i></button>`,
    )
    .join("");
  renderShelfGrid(shelfBox);

  // ── 盒子列表页 ──
  document.getElementById("deck-cats")!.innerHTML = scan.boxes.length
    ? scan.boxes
        .map(
          (b) => `
      <button class="deck-cat" data-id="${esc(b.id)}" title="查看「${esc(b.name)}」收纳架">
        <i style="background:${esc(b.color)}"></i>
        <span>${esc(b.name)}</span>
        <b>${b.count}</b>
      </button>`,
        )
        .join("")
    : `<div class="deck-empty">还没有启用的收纳盒</div>`;

  // ── 待整理页 ──
  const todoRoot = document.getElementById("deck-todo")!;
  todoRoot.innerHTML = scan.items.length
    ? scan.items
        .slice(0, 5)
        .map(
          (i) => `
      <button class="deck-todo-item" data-path="${esc(i.path)}" data-cat="${esc(i.category ?? "inbox")}"
        title="点击收纳到 ${esc(i.category ?? "收纳盒")}">
        <span>${esc(i.name)}</span>
      </button>`,
        )
        .join("") +
      (scan.items.length > 5 ? `<div class="deck-todo-more">还有 ${scan.items.length - 5} 项…</div>` : "")
    : `<div class="deck-empty">桌面很干净 ✓</div>`;
}

/** 收纳架卡片网格（岛仔置物架：5 卡/行，滚轮翻页；只记位置、双击打开原文件） */
function renderShelfGrid(box: { items: DesktopItem[]; color: string } | null | undefined): void {
  const grid = document.getElementById("deck-shelf")!;
  if (!box || !box.items.length) {
    grid.innerHTML = `<div class="deck-empty">把文件拖到月台，自动归位<br><span class="deck-empty-sub">或从「待整理」页一键收纳</span></div>`;
    return;
  }
  grid.innerHTML = box.items
    .map((item) => {
      const ic = icons[item.path];
      const icon = ic
        ? `<img class="ficon" src="${ic}" alt="" draggable="false">`
        : extBadge(item, box.color);
      return `
      <div class="shelf-item" data-path="${esc(item.path)}" title="${esc(item.name)} · ${esc(fmtTime(item.mtimeMs))}">
        ${icon}
        <div class="shelf-item-name">${esc(item.name)}</div>
      </div>`;
    })
    .join("");
  void grid.style.setProperty("--cols", String(SHELF_COLS));
}

/** 收纳架卡片右键菜单（岛仔三件套 + 收纳特有操作） */
function shelfItemMenu(path: string, x: number, y: number): void {
  const box = scan?.boxes.find((b) => b.id === shelfCat);
  const item = box?.items.find((i) => i.path === path);
  if (!item) return;
  const entries: Parameters<typeof openMenu>[2] = [
    { label: "打开", action: () => void api.open(item.path).catch(() => showDeckToast("文件已移动或删除")) },
    { label: "在资源管理器中显示", action: () => void api.reveal(item.path) },
    {
      label: "复制完整路径",
      action: () => {
        void navigator.clipboard.writeText(item.path).then(
          () => showDeckToast("路径已复制"),
          () => showDeckToast("复制失败"),
        );
      },
    },
  ];
  if (scan && scan.boxes.length > 1) {
    entries.push({ sep: true });
    for (const b of scan.boxes) {
      if (b.id === shelfCat) continue;
      entries.push({
        label: `移入「${b.name}」`,
        action: () =>
          void api
            .organizePaths([item.path], b.id)
            .then((r) => showDeckToast(r.moved.length ? `已移入「${b.name}」` : "移动失败（详见日志）")),
      });
    }
  }
  entries.push({ sep: true });
  entries.push({
    label: "还原到桌面",
    action: () =>
      void api
        .restore([item.path])
        .then((r) => showDeckToast(r.moved.length ? "已还原到桌面" : "还原失败（详见日志）")),
  });
  entries.push({
    label: "删除（进回收站）",
    danger: true,
    confirmText: "再点一次确认删除…",
    action: () =>
      void api
        .deleteToTrash([item.path])
        .then((r) => showDeckToast(r.failed.length ? "删除失败（详见日志）" : "已删除到回收站")),
  });
  openMenu(x, y, entries);
}

let toastTimer = 0;
function showDeckToast(msg: string): void {
  const el = document.getElementById("deck-toast");
  if (!el) return;
  el.textContent = msg;
  el.classList.add("show");
  clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => el.classList.remove("show"), 2400);
}

// ── 两阶段危险确认（吸纳岛仔「危险操作 3s 内二次点击」）─────────────
// 全部还原是「把收纳区文件全部放回桌面」的不可撤销反向操作，误触代价高；
// 单条删除进回收站虽可恢复，但批量误删仍应避免。机制：
//   第一次点击 → 按钮变红 + 文案变「再点一次确认…」；
//   3s 内第二次点击 → 真正执行；超时未点 → 自动复位。
let restoreArmed = false;
let restoreArmTimer = 0;
const RESTORE_LABEL = "还原"; // 按钮常态文案（armed 态读 DOM 会读到「再点确认」，不能从 DOM 取 original）
function twoStageRestore(): void {
  const btn = document.getElementById("deck-restore")!;
  const span = btn.querySelector("span")!;
  if (restoreArmed) {
    clearTimeout(restoreArmTimer);
    restoreArmed = false;
    btn.classList.remove("armed");
    span.textContent = RESTORE_LABEL;
    void api.restoreAll().catch(() => {});
    return;
  }
  restoreArmed = true;
  btn.classList.add("armed");
  span.textContent = "再点确认";
  clearTimeout(restoreArmTimer);
  restoreArmTimer = window.setTimeout(() => {
    restoreArmed = false;
    btn.classList.remove("armed");
    span.textContent = RESTORE_LABEL;
  }, 3000);
}
