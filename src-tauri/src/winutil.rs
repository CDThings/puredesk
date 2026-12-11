//! Windows 平台工具：已知文件夹定位、窗口置底（钉在桌面上层、普通窗口下层）。

use std::path::PathBuf;
use tauri::WebviewWindow;

/// FILE_ATTRIBUTE_REPARSE_POINT：junction/symlink 标记位。
/// 带此属性的条目一律不参与扫描/整理/复制，防止成环路径进入收纳流。
pub const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

#[cfg(windows)]
pub fn known_folder(folder_id: &windows_sys::core::GUID) -> Option<PathBuf> {
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::SHGetKnownFolderPath;

    unsafe {
        let mut p: windows_sys::core::PWSTR = std::ptr::null_mut();
        let hr = SHGetKnownFolderPath(folder_id, 0, std::ptr::null_mut(), &mut p);
        if hr == 0 && !p.is_null() {
            let len = (0..).take_while(|&i| *p.add(i) != 0).count();
            let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
            CoTaskMemFree(p as *const _ as *mut _);
            Some(PathBuf::from(s))
        } else {
            if !p.is_null() {
                CoTaskMemFree(p as *const _ as *mut _);
            }
            None
        }
    }
}

pub fn desktop_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::FOLDERID_Desktop;
        known_folder(&FOLDERID_Desktop)
    }
    #[cfg(not(windows))]
    {
        dirs::desktop_dir()
    }
}

pub fn public_desktop_dir() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::FOLDERID_PublicDesktop;
        known_folder(&FOLDERID_PublicDesktop)
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// 把收纳盒窗口钉到 Z 序最底（壁纸与桌面图标之上，所有普通窗口之下）。
/// 纯装饰性操作，失败无副作用。
pub fn pin_to_bottom(win: &WebviewWindow) -> Result<(), String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        };
        let h = win.hwnd().map_err(|e| e.to_string())?;
        unsafe {
            SetWindowPos(
                h.0 as *mut _,
                HWND_BOTTOM,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = win;
    }
    Ok(())
}

/// 设置文件/文件夹的「隐藏」属性（用于隐藏桌面上的收纳文件夹）。
/// 保留其他属性位，只增删 HIDDEN 位。失败（如低完整性令牌）返回 false。
pub fn set_hidden(path: &std::path::Path, hidden: bool) -> bool {
  #[cfg(windows)]
  {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
      GetFileAttributesW, SetFileAttributesW, FILE_ATTRIBUTE_HIDDEN,
    };
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);
    unsafe {
      let attrs = GetFileAttributesW(wide.as_ptr());
      if attrs == u32::MAX {
        return false;
      }
      let new_attrs = if hidden {
        attrs | FILE_ATTRIBUTE_HIDDEN
      } else {
        attrs & !FILE_ATTRIBUTE_HIDDEN
      };
      SetFileAttributesW(wide.as_ptr(), new_attrs) != 0
    }
  }
  #[cfg(target_os = "macos")]
  {
    // macOS 的「隐藏文件」= chflags 的 hidden 标志位（Finder 隐藏文件机制）
    let flag = if hidden { "hidden" } else { "nouchg" };
    let mut cmd = std::process::Command::new("chflags");
    cmd.arg(flag).arg(path);
    crate::proxy::strip_proxy_env(&mut cmd); // 子进程不继承代理变量（环境约定）
    cmd.status()
      .map(|s| s.success())
      .unwrap_or(false)
  }
  #[cfg(not(any(windows, target_os = "macos")))]
  {
    let _ = (path, hidden);
    false
  }
}

/// 僵尸 WebView2 自愈：清理上一次被强杀/崩溃遗留的 puredesk 孤儿 msedgewebview2 进程。
/// 僵尸进程会锁住 EBWebView 数据目录，导致新建 WebView 报 0x800700AA「资源在使用中」
/// （主面板 12 次重试全败的根因）。按命令行含 "puredesk"（不区分大小写）识别，
/// 绝不误伤其他应用的 WebView2 子进程。返回被清理的进程数（0 = 无需清理）。
#[cfg(windows)]
pub fn kill_stale_webview2() -> Option<usize> {
    // 快速探测：系统里根本没有 msedgewebview2 时，省掉较慢的 CIM 查询
    let mut probe = std::process::Command::new("tasklist");
    probe.args(["/FI", "IMAGENAME eq msedgewebview2.exe", "/NH"]);
    crate::proxy::strip_proxy_env(&mut probe); // 子进程不继承代理变量（环境约定）
    let probe = probe.output().ok()?;
    let probe_text = String::from_utf8_lossy(&probe.stdout);
    if !probe_text.to_ascii_lowercase().contains("msedgewebview2") {
        return Some(0);
    }
    // 按命令行特征找出属于 puredesk 的 webview 子进程并结束
    let mut ps = std::process::Command::new("powershell");
    ps.args([
        "-NoProfile", "-NonInteractive", "-Command",
        "Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | Where-Object { $_.CommandLine -like '*puredesk*' } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue; Write-Output $_.ProcessId }",
    ]);
    crate::proxy::strip_proxy_env(&mut ps); // 子进程不继承代理变量（环境约定）
    let out = ps.output().ok()?;
    let n = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty() && l.trim().chars().all(|c| c.is_ascii_digit()))
        .count();
    Some(n)
}

#[cfg(not(windows))]
pub fn kill_stale_webview2() -> Option<usize> {
    None
}
