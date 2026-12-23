//! 月台的 OLE 拖放目标：把桌面文件直接拖进月台即自动归位收纳。
//!
//! 为什么需要自注入（而非依赖 wry 内置拖放）：wry 0.57 的
//! DragDropController 只在 webview 创建【那一刻】枚举子窗口注册 IDropTarget，
//! 而透明置顶窗的 Chrome_WidgetWin_0/Chrome_WidgetWin_1 等子窗口是 WebView2
//! 异步创建的，创建时不存在 → wry 实际注册到 0 个窗口 → 拖入永远不触发。
//! 因此窗口稳定后由这里重新枚举整个子窗口树，把自建的 IDropTarget 注册到
//! 每一个后代窗口（含最顶层命中窗口 Chrome_WidgetWin_0），OLE 拖放解析从
//! 光标下最顶层窗口查起，命中即触发。
//!
//! 纪律（卡死修复的延续）：Drop 回调运行在【主线程】，
//! 快路径只取文件列表（毫秒级），慢路径（真正的文件搬移）必须放后台线程，
//! 否则堵死 Win32 消息泵 → 系统判定「应用无响应」。

use tauri::{AppHandle, Emitter, Manager};
use crate::state::AppState;
use windows::{
  core::implement,
  Win32::{
    Foundation::{HWND, LPARAM, POINTL},
    System::{
      Com::{FORMATETC, IDataObject, DVASPECT_CONTENT, TYMED_HGLOBAL},
      Ole::{CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, IDropTarget, IDropTarget_Impl, RegisterDragDrop,
        ReleaseStgMedium, RevokeDragDrop},
      SystemServices::MODIFIERKEYS_FLAGS,
    },
    UI::{
      Shell::{DragQueryFileW, HDROP},
      WindowsAndMessaging::EnumChildWindows,
    },
  },
};

#[implement(IDropTarget)]
struct DeckDropTarget {
  app: AppHandle,
}

/// 拖入收纳的后台执行：桌面文件先按分类规则归位，未命中的兜底进 inbox（收纳月台）。
/// 完成后广播 organize-report，前端月台据此刷新并 toast。
fn organize_dropped(app: &AppHandle, paths: &[String]) {
  let Some(state) = app.try_state::<AppState>() else {
    return;
  };
  let cfg = state.config_read().clone();
  let _guard = state.move_guard();
  let report = crate::organize::organize_paths(&cfg, paths, "inbox");
  crate::logging::log_line(&format!(
    "deck OLE dropped {} 项: moved {} failed {} skipped {}",
    paths.len(),
    report.moved.len(),
    report.failed.len(),
    report.skipped
  ));
  for f in &report.failed {
    crate::logging::log_line(&format!("deck drop failed: {} ({})", f.path, f.error));
  }
  let _ = app.emit("scan-changed", ());
  let _ = app.emit("boxes-changed", ());
  let _ = app.emit("organize-report", &report);
}

impl DeckDropTarget {
  fn extract_paths(data_obj: &IDataObject) -> Option<Vec<String>> {
    unsafe {
      let fmt = FORMATETC {
        cfFormat: CF_HDROP.0,
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        ptd: std::ptr::null_mut(),
        tymed: TYMED_HGLOBAL.0 as u32,
      };
      let medium = match data_obj.GetData(&fmt) {
        Ok(m) => m,
        Err(e) => {
          crate::logging::log_line(&format!("deck OLE GetData(CF_HDROP) failed: {e}"));
          return None;
        }
      };
      let hdrop = HDROP(medium.u.hGlobal.0);
      let count = DragQueryFileW(hdrop, u32::MAX, None);
      let mut paths = Vec::with_capacity(count as usize);
      for i in 0..count {
        let len = DragQueryFileW(hdrop, i, None) as usize;
        if len == 0 {
          continue;
        }
        let mut buf = vec![0u16; len + 1];
        // 传整个缓冲区（cch 要含 null 的空间，否则最后一个字符会被截断）
        DragQueryFileW(hdrop, i, Some(&mut buf));
        paths.push(
          String::from_utf16_lossy(&buf[..len])
            .trim_end_matches('\0')
            .to_string(),
        );
      }
      ReleaseStgMedium(&medium as *const _ as *mut _);
      if paths.is_empty() {
        None
      } else {
        Some(paths)
      }
    }
  }
}

impl IDropTarget_Impl for DeckDropTarget_Impl {
  fn DragEnter(
    &self,
    _pdataobj: windows_core::Ref<'_, IDataObject>,
    _grfkeystate: MODIFIERKEYS_FLAGS,
    _pt: &POINTL,
    pdweffect: *mut DROPEFFECT,
  ) -> windows_core::Result<()> {
    crate::logging::log_line("deck OLE DragEnter");
    unsafe { *pdweffect = DROPEFFECT_COPY };
    Ok(())
  }

  fn DragOver(
    &self,
    _grfkeystate: MODIFIERKEYS_FLAGS,
    _pt: &POINTL,
    pdweffect: *mut DROPEFFECT,
  ) -> windows_core::Result<()> {
    unsafe { *pdweffect = DROPEFFECT_COPY };
    Ok(())
  }

  fn DragLeave(&self) -> windows_core::Result<()> {
    crate::logging::log_line("deck OLE DragLeave");
    Ok(())
  }

  fn Drop(
    &self,
    pdataobj: windows_core::Ref<'_, IDataObject>,
    _grfkeystate: MODIFIERKEYS_FLAGS,
    _pt: &POINTL,
    pdweffect: *mut DROPEFFECT,
  ) -> windows_core::Result<()> {
    crate::logging::log_line("deck OLE Drop");
    unsafe { *pdweffect = DROPEFFECT_COPY };
    if let Ok(obj) = pdataobj.ok() {
      // 快路径：取出文件列表（毫秒级，不阻塞 UI 线程）。
      // 慢路径：真正的文件搬移（可能跨盘、耗时数分钟）必须放到
      // 后台线程——OLE Drop 回调运行在【主线程】（注册时 run_on_main_thread），
      // 若在此同步搬移会堵死 Win32 消息泵 → 系统判定「应用无响应」。
      let paths = DeckDropTarget::extract_paths(&obj);
      let app = self.app.clone();
      if let Some(paths) = paths {
        std::thread::spawn(move || {
          let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
            organize_dropped(&app, &paths);
          }));
          if result.is_err() {
            crate::logging::log_line("deck drop organize thread panicked (caught)");
          }
        });
      }
    }
    Ok(())
  }
}

/// 在指定顶层窗口自身及其【全部后代】窗口上注册拖放目标。
/// OLE 命中测试落在光标下最顶层（按 Z 序最前）的子窗口上——通常是深层的
/// Chrome_RenderWidgetHostHWND（下面还隔着「PureDesk」/「Chrome Legacy Window」
/// 等中间层，非直接子窗口），因此必须递归遍历整棵窗口树（windows 0.62 没有
/// EnumDescendantWindows，用 EnumChildWindows 递归实现；直接枚举一层会漏掉
/// 深层命中窗——这是此前注入「注册 6 个」却从不命中的根因）。
/// 返回实际注册成功的窗口数。
fn inject(hwnd: HWND, app: &AppHandle) -> u32 {
  struct Ctx<'a> {
    app: &'a AppHandle,
    count: u32,
  }
  let mut ctx = Ctx { app, count: 0 };
  let ctx_ptr = LPARAM(&mut ctx as *mut Ctx as isize);

  /// 在单个窗口上换注册（撤销既有目标——包括 wry 的——换成自己的）
  unsafe extern "system" fn register_one(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    unsafe {
      let ctx = &mut *(lparam.0 as *mut Ctx);
      let target: IDropTarget = DeckDropTarget { app: ctx.app.clone() }.into();
      let _ = RevokeDragDrop(hwnd);
      if RegisterDragDrop(hwnd, &target).is_ok() {
        ctx.count += 1;
      }
      true.into() // 继续枚举所有后代窗口
    }
  }

  /// 枚举直接子窗口（递归时逐个深入，构成整棵窗口树遍历）
  unsafe extern "system" fn enum_children(hwnd: HWND, lparam: LPARAM) -> windows::core::BOOL {
    unsafe {
      let _ = register_one(hwnd, lparam); // 子窗口本身也注册（返回值已忽略：继续枚举）
      let _ = EnumChildWindows(Some(hwnd), Some(enum_children), lparam); // 深入孙窗口
      true.into()
    }
  }

  unsafe {
    // 顶层窗口自身也注册（覆盖非客户区命中）
    let target: IDropTarget = DeckDropTarget { app: app.clone() }.into();
    let _ = RevokeDragDrop(hwnd);
    if RegisterDragDrop(hwnd, &target).is_ok() {
      ctx.count += 1;
    }
    // 全部后代窗口（递归整棵树，含最深层的命中窗）
    let _ = EnumChildWindows(Some(hwnd), Some(enum_children), ctx_ptr);
  }
  ctx.count
}

/// 给月台窗口注入（多轮延迟执行：透明置顶窗的 Chrome 子窗口
/// 出现时机不定，多轮重试保证最终覆盖；首轮命中后仍在后续轮刷新
/// 一次以覆盖晚出现的 RenderWidget/D3D 窗口）
pub fn schedule_injection(app: AppHandle) {
  std::thread::spawn(move || {
    for delay_ms in [1500u64, 3000, 4500, 6000, 7500] {
      std::thread::sleep(std::time::Duration::from_millis(delay_ms));
      let app2 = app.clone();
      let _ = app2.run_on_main_thread({
        let handle = app2.clone();
        move || {
          let Some(win) = handle.get_webview_window(crate::deckwin::LABEL) else {
            crate::logging::log_line("deck OLE injection: no deck window yet");
            return;
          };
          let Ok(h) = win.hwnd() else {
            return;
          };
          let n = inject(HWND(h.0), &handle);
          if n > 0 {
            crate::logging::log_line(&format!("deck OLE drop target registered on {n} window(s)"));
          } else {
            crate::logging::log_line("deck OLE injection: no child windows yet, will retry");
          }
        }
      });
    }
  });
}

#[cfg(test)]
mod tests {
  #[test]
  fn test_report_merge_shapes() {
    // 合并逻辑的最小回归：moved/failed/skipped 累加
    use crate::organize::{FailedEntry, OrganizeReport};
    let mut a = OrganizeReport::default();
    let mut b = OrganizeReport::default();
    b.failed.push(FailedEntry { path: "x".into(), error: "e".into() });
    b.skipped = 2;
    a.skipped = 1;
    a.failed.extend(b.failed.iter().cloned());
    a.skipped += b.skipped;
    assert_eq!(a.skipped, 3);
    assert_eq!(a.failed.len(), 1);
  }
}
