// 轻量右键菜单
export interface MenuEntry {
  label?: string;
  danger?: boolean;
  /** 危险操作两阶段确认：设为「再次点击确认…」文案。
   *  有该字段的项第一次点击变红待确认（不关菜单），3s 内二次点击才执行 action，超时复位。 */
  confirmText?: string;
  action?: () => void;
  sep?: boolean;
}

let el: HTMLDivElement | null = null;
let confirmTimer = 0; // 两阶段确认的复位计时器（避免多个危险项共用 timer 互相覆盖）

export function closeMenu(): void {
  if (el) {
    el.remove();
    el = null;
    document.removeEventListener("pointerdown", onOutside, true);
    clearTimeout(confirmTimer);
  }
}

function onOutside(ev: PointerEvent): void {
  if (el && !el.contains(ev.target as Node)) closeMenu();
}

export function openMenu(x: number, y: number, entries: MenuEntry[]): void {
  closeMenu();
  el = document.createElement("div");
  el.className = "ctx-menu";
  for (const e of entries) {
    if (e.sep) {
      const s = document.createElement("div");
      s.className = "ctx-sep";
      el.appendChild(s);
      continue;
    }
    const b = document.createElement("button");
    b.className = "ctx-item" + (e.danger ? " danger" : "");
    b.textContent = e.label ?? "";
    if (e.confirmText && e.action) {
      // 两阶段危险确认（岛仔同款）：第一次点击变红待确认，3s 内再点才执行；超时自动复位
      b.dataset.confirm = e.confirmText;
      b.addEventListener("click", (ev) => {
        ev.stopPropagation();
        const pending = b.classList.contains("confirming");
        if (pending) {
          clearTimeout(confirmTimer);
          closeMenu();
          e.action!();
        } else {
          b.classList.add("confirming");
          b.textContent = e.confirmText!;
          confirmTimer = window.setTimeout(() => {
            b.classList.remove("confirming");
            b.textContent = e.label ?? "";
          }, 3000);
        }
      });
    } else {
      b.addEventListener("click", () => {
        closeMenu();
        e.action?.();
      });
    }
    el.appendChild(b);
  }
  document.body.appendChild(el);
  const rect = el.getBoundingClientRect();
  el.style.left = `${Math.max(4, Math.min(x, window.innerWidth - rect.width - 8))}px`;
  el.style.top = `${Math.max(4, Math.min(y, window.innerHeight - rect.height - 8))}px`;
  document.addEventListener("pointerdown", onOutside, true);
  window.addEventListener("blur", closeMenu, { once: true });
}

// 全局：Escape / 右键空白处关闭
window.addEventListener("keydown", (e) => {
  if (e.key === "Escape") closeMenu();
});
window.addEventListener("contextmenu", (e) => {
  const t = e.target as HTMLElement;
  if (!t.closest("[data-ctx]")) closeMenu();
});
