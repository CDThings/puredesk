//! Windows 平台工具：已知文件夹定位、启动失败弹窗、僵尸 WebView2 清理。

use std::path::PathBuf;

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

/// 启动失败的显性化弹窗（release 无控制台，静默 panic 对用户不可见）：
/// 对话框写明失败阶段、日志位置与处置建议，让用户知道「发生了什么、去哪查」。
/// 在 run() 的 build 失败分支调用；调用方随后 process::exit(1)。
#[cfg(windows)]
pub fn show_fatal(title: &str, body: &str) {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    let wt: Vec<u16> = OsStr::new(title).encode_wide().chain(std::iter::once(0)).collect();
    let wb: Vec<u16> = OsStr::new(body).encode_wide().chain(std::iter::once(0)).collect();
    unsafe {
        MessageBoxW(std::ptr::null_mut(), wb.as_ptr(), wt.as_ptr(), MB_OK | MB_ICONERROR);
    }
}

/// 非 Windows（macOS CI）：无 GUI 弹窗，写到 stderr 即可
#[cfg(not(windows))]
pub fn show_fatal(_title: &str, body: &str) {
    eprintln!("{body}");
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

/// 当前进程令牌的完整性级别（integrity level）subauthority：
/// Untrusted=0, Low=0x1000, Medium=0x2000, High=0x3000, System=0x4000。
/// 检测失败返回 0（调用方必须按「未知」处理而非「低」处理——
/// 用 `is_low_integrity` 判定：`il != 0 && il < 0x2000` 才算低完整性）。
///
/// 经典故障背景：E:\codespace 源码树被打 Low Mandatory Label 时，dev exe
/// 原地运行即 Low IL 进程，WebView2 拒绝初始化任何用户数据目录（0x800700AA
/// 「资源在使用中」12 次重试全败），且系统里并无僵尸 msedgewebview2——
/// 必须先识别 IL 才能给出正确诊断而非盲重试。
#[cfg(windows)]
pub fn current_integrity_level() -> u32 {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        Security::{
            GetSidSubAuthority, GetSidSubAuthorityCount, GetTokenInformation,
            TokenIntegrityLevel, TOKEN_QUERY,
        },
        System::Threading::{GetCurrentProcess, OpenProcessToken},
    };
    let mut tok: windows_sys::Win32::Foundation::HANDLE = std::ptr::null_mut();
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut tok) } == 0 {
        return 0;
    }
    let result = unsafe {
        // 首次调用（NULL 缓冲）约定会返回 FALSE 但填好 needed——不能按失败判 0
        let mut needed: u32 = 0;
        let _ = GetTokenInformation(tok, TokenIntegrityLevel, std::ptr::null_mut(), 0, &mut needed);
        if needed == 0 {
            0
        } else {
            let buf = vec![0u8; needed as usize];
            if GetTokenInformation(tok, TokenIntegrityLevel, buf.as_ptr() as *mut _, needed, &mut needed)
                == 0
            {
                0
            } else {
                // TOKEN_MANDATORY_LABEL { SID }：读指向 SID 的指针再取末段 subauthority
                let sid: *mut core::ffi::c_void = *(buf.as_ptr() as *const *mut _);
                if sid.is_null() {
                    0
                } else {
                    let count = *GetSidSubAuthorityCount(sid) as usize;
                    *GetSidSubAuthority(sid, (count - 1) as u32)
                }
            }
        }
    };
    unsafe { CloseHandle(tok) };
    result
}

/// 非 Windows（macOS WKWebView 无完整性级别限制）：恒返回 0 = 未知/不适用。
#[cfg(not(windows))]
pub fn current_integrity_level() -> u32 {
    0
}

/// 完整性级别阈值分类（纯函数，双平台可测）。
/// 完整性 SID 的 subauthority 真实取值（注意不是 4 的幂次放大值）：
/// Untrusted=0 / Low=0x1000 / Medium=0x2000 / High=0x3000 / System=0x4000。
#[must_use]
pub fn il_category(il: u32) -> &'static str {
    match il {
        0 => "unknown",
        0x1000 => "low",
        0x2000 => "medium",
        0x3000 => "high",
        0x4000 => "system",
        _ => "untrusted-or-lower",
    }
}

/// 低完整性判定（WebView2 无法在此之下初始化用户数据目录）：
/// 与 `il_category` 阈值一致；未知(0)/Medium/High/System 均返回 false。
#[must_use]
pub fn is_low_integrity(il: u32) -> bool {
    il != 0 && il < 0x2000
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 回归：阈值以完整性 SID 真实 subauthority 为准（Low=0x1000，Medium=0x2000）；
    /// 未知(0) 必须归「unknown」而非低完整性——检测失败不得触发快速失败误报。
    #[test]
    fn test_il_category() {
        assert_eq!(il_category(0), "unknown");
        assert_eq!(il_category(0x1000), "low");
        assert_eq!(il_category(0x2000), "medium");
        assert_eq!(il_category(0x3000), "high");
        assert_eq!(il_category(0x4000), "system");
        // 判定式与调用处一致（is_low_integrity）：只有「非 0 且 < 0x2000」才算低完整性
        for il in [0u32, 0x1000, 0x2000, 0x3000, 0x4000] {
            assert_eq!(is_low_integrity(il), il == 0x1000, "il=0x{il:X}");
        }
    }
}

/// 截屏/录屏隐藏（吸纳岛仔「截屏隐藏」）：`SetWindowDisplayAffinity` 让指定
/// 顶层窗口不出现在系统截屏/录屏/远程桌面画面中（Win10 2004+，旧系统无此
/// 函数→返回 false 无害）。仅对顶层 HWND 有效。
///
/// 月台是透明置顶窗，截屏时它不该出现在用户的桌面截图里（收纳隐私 + 桌面
/// 整洁）；「还原显示」传 `false` 即 `WDA_NONE`。
#[cfg(windows)]
pub fn set_window_capture_hidden(hwnd: isize, hidden: bool) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::SetWindowDisplayAffinity;
    const WDA_NONE: u32 = 0;
    const WDA_EXCLUDEFROMCAPTURE: u32 = 0x11;
    unsafe { SetWindowDisplayAffinity(hwnd as _, if hidden { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE }) != 0 }
}

#[cfg(not(windows))]
pub fn set_window_capture_hidden(_hwnd: isize, _hidden: bool) -> bool {
    false
}

/// 点击穿透（吸纳岛仔「鼠标穿透」）：开关 `WS_EX_TRANSPARENT | WS_EX_LAYERED`
/// 后，鼠标事件直接穿过窗口落到下层（窗口仍可见，可用作纯展示浮层）。
/// 只对顶层 HWND 有效；传 `false` 恢复交互。
#[cfg(windows)]
pub fn set_click_passthrough(hwnd: isize, pass: bool) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_LAYERED, WS_EX_TRANSPARENT,
    };
    unsafe {
        let old = GetWindowLongPtrW(hwnd as _, GWL_EXSTYLE);
        let mut v = old;
        if pass {
            v |= (WS_EX_TRANSPARENT | WS_EX_LAYERED) as isize;
        } else {
            v &= !(WS_EX_TRANSPARENT | WS_EX_LAYERED) as isize;
        }
        // 目标值与当前值相同 → 无需变更（避免对 WebView2 窗口无谓的 exstyle 写入）
        if v == old {
            return true;
        }
        // SetWindowLongPtrW 成功时返回「旧值」（即 old），失败返回 -1；据此判定
        SetWindowLongPtrW(hwnd as _, GWL_EXSTYLE, v) == old
    }
}

#[cfg(not(windows))]
pub fn set_click_passthrough(_hwnd: isize, _pass: bool) -> bool {
    false
}
