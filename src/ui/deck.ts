// 月台：屏幕顶部的常驻状态胶囊（悬浮于桌面之上，展示收纳区全局状态）。
// 平时收起只显示计数，鼠标靠近向下展开收纳明细与快捷操作；
// organize-report 到达时播放"活动"动画；全屏应用在前台时后端自动让位。
// 数据来自 scan-changed/boxes-changed 全量刷新。
import { listen } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { api } from "../api";
import type { OrganizeReport, ScanPayload } from "../api";
import { esc, svg } from "../util";

let scan: ScanPayload | null = null;
let expanded = false;
let page = 0; // 0=收纳盒明细 / 1=待整理+操作
let pinned = false;
let lastSig = "";
let collapseTimer = 0;
let activityTimer = 0;

export function initDeck(): void {
  const app = document.getElementById("app")!;
  app.innerHTML = `
    <div class="deck" id="deck">
      <div class="deck-pill" id="deck-pill" title="月台 · 悬停查看收纳区 · 点击打开主面板">
        <span class="deck-ico">${svg.inbox}</span>
        <span class="deck-label">月台</span>
        <span class="deck-stored" id="deck-stored">…</span>
        <span class="deck-badge" id="deck-pending" hidden>0</span>
        <span class="deck-ok" id="deck-ok" hidden>${svg.check}</span>
        <button class="deck-grip" id="deck-grip" title="拖动调整月台的位置">${svg.grip}</button>
        <span class="deck-activity" id="deck-activity" hidden></span>
      </div>
      <div class="deck-panel" id="deck-panel" hidden>
        <div class="deck-pages">
          <div class="deck-page active" id="deck-page-cats">
            <div class="deck-page-head">收纳盒</div>
            <div class="deck-cats" id="deck-cats"></div>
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
        </div>
        <div class="deck-panel-foot">
          <span class="deck-dots" id="deck-dots" title="滚轮翻页"><i class="on"></i><i></i></span>
          <button class="deck-pin" id="deck-pin" title="钉住面板（移开鼠标也不收起）">${svg.pin}</button>
        </div>
      </div>
    </div>`;

  bind();
  void listen("scan-changed", () => void debouncedRefresh());
  void listen("boxes-changed", () => void debouncedRefresh());
  void listen("organize-report", (e) => onReport(e.payload as OrganizeReport));
  void refresh();
}

let timer = 0;
function debouncedRefresh(): void {
  clearTimeout(timer);
  timer = window.setTimeout(() => void refresh(), 200);
}

async function refresh(): Promise<void> {
  try {
    scan = await api.scan();
  } catch {
    return;
  }
  render();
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
    const cat = el.closest<HTMLElement>(".deck-cat");
    if (cat?.dataset.id) {
      void api.showBox(cat.dataset.id).catch(() => {});
      return;
    }
    const todo = el.closest<HTMLElement>(".deck-todo-item");
    if (todo?.dataset.path) {
      void api.organizePaths([todo.dataset.path], todo.dataset.cat ?? "inbox").catch(() => {});
      return;
    }
    if (el.id === "deck-pin" || el.closest("#deck-pin")) togglePin();
  });

  document.getElementById("deck-organize")!.addEventListener("click", () =>
    void api.organize().catch(() => {}),
  );
  document.getElementById("deck-undo")!.addEventListener("click", () =>
    void api.undoLastOrganize().catch(() => {}),
  );
  document.getElementById("deck-restore")!.addEventListener("click", () =>
    void api.restoreAll().catch(() => {}),
  );
  document.getElementById("deck-open")!.addEventListener("click", () => {
    if (scan) void api.open(scan.storageRoot).catch(() => {});
  });

  // 滚轮翻页（展开面板内滚轮切页）
  panel.addEventListener("wheel", (e) => {
    e.preventDefault();
    setPage(page + (e.deltaY > 0 ? 1 : -1));
  }, { passive: false });
}

/** 钉住：面板保持展开，移开鼠标/失焦都不收起 */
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
  const n = Math.max(0, Math.min(1, p));
  if (n === page) return;
  page = n;
  document.getElementById("deck-page-cats")!.classList.toggle("active", n === 0);
  document.getElementById("deck-page-todo")!.classList.toggle("active", n === 1);
  document.querySelectorAll<HTMLElement>("#deck-dots i").forEach((d, i) =>
    d.classList.toggle("on", i === n),
  );
}

/** organize-report 到达：胶囊"活动"动画 + 短暂结果反馈 */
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
    void refresh();
  }, 2400);
  void refresh();
}

function render(): void {
  if (!scan) return;
  const stored = scan.boxes.reduce((a, b) => a + b.count, 0);
  const pending = scan.items.length;
  const sig =
    `${stored}|${pending}|` +
    scan.boxes.map((b) => `${b.id}:${b.count}`).join(",") +
    `|${scan.items.slice(0, 6).map((i) => i.path).join(",")}`;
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

  document.getElementById("deck-cats")!.innerHTML = scan.boxes.length
    ? scan.boxes
        .map(
          (b) => `
      <button class="deck-cat" data-id="${esc(b.id)}" title="显示「${esc(b.name)}」收纳盒">
        <i style="background:${esc(b.color)}"></i>
        <span>${esc(b.name)}</span>
        <b>${b.count}</b>
      </button>`,
        )
        .join("")
    : `<div class="deck-empty">还没有启用的收纳盒</div>`;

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
