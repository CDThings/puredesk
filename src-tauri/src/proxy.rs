//! 代理环境变量健壮性审计（对应"死代理"事故复盘）。
//!
//! PureDesk 是纯本地收纳软件，自身不做任何出站 HTTP 请求（无 reqwest/LLM/更新检查），
//! 因此「降级直连」不会改变软件行为；但进程环境里继承到的陈旧代理变量（如旧 explorer
//! 链条残留的 `http://127.0.0.1:7897`，而 7897 已无监听）仍会影响：
//! - WebView2 运行时/引导程序的出站流量（Tauri 进程内 webview 继承系统/环境代理）；
//! - 未来若加入出站请求（云同步等），无校验继承 = 全站瘫痪。
//!
//! 本模块在启动时读入代理变量、清洗并做 TCP 可达性探测，把结论写入日志与
//! 诊断命令，让用户能自助发现"代理 X 不可达"。拆成三段保证可测性与确定性：
//! - `pick_proxy`：纯函数（清洗/优先级/协议校验），全量单测、不碰网络；
//! - `probe`：2s TCP 可达性探测（唯一 I/O）；
//! - `self_check`：组合前两者。
//!
//! 子进程环境约定（事故 B 段）：`strip_proxy_env` 保证本软件 spawn 的所有子进程
//! 都不继承代理变量——陈旧"死代理"不会被传播给任何子进程。

use std::net::ToSocketAddrs;
use std::time::Duration;

/// 探测代理端口可达性的超时上限（事故要求 2~3s，避免启动卡顿）
const PROBE_TIMEOUT: Duration = Duration::from_millis(2000);

/// 本软件会读到的全部代理变量名（启动审计与子进程清洗共用同一份清单）。
pub const PROXY_ENV_NAMES: [&str; 6] = [
    "HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProxyStatus {
    /// 环境变量未设置（或清洗后为空）
    Absent,
    /// 值存在但协议不是 http/https（如 socks5）——不做路由，仅记录诊断，绝不 panic
    UnsupportedScheme { raw: String, scheme: String },
    /// 端口 TCP 可达，代理可用
    Reachable { url: String, source: String },
    /// 端口无监听/超时（"死代理"）：软件自身不出站请求，功能不受影响；
    /// 记录诊断供用户自助修复（改代理 / 直连 / 清系统变量 / 重启 explorer）
    Unreachable { url: String, source: String },
}

/// 纯函数阶段的挑选结果（不含网络探测）
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pick {
    /// 没有任何可用的代理变量
    None,
    /// 清洗后非空但协议不支持（仅诊断，不路由、不 panic）
    Unsupported { value: String, scheme: String },
    /// 取到清洗后的第一个合法值（优先级：HTTPS 系 > HTTP 系 > ALL 系）
    Picked { url: String, source: String },
}

/// 从原始 (变量名, 原始值) 列表挑出生效代理：去首尾空白、优先级排序、协议限 http/https。
/// 纯函数（无 I/O），可全量单测。
pub fn pick_proxy(raw: &[(String, String)]) -> Pick {
    let by_name = |n: &str| raw.iter().find(|(k, _)| k == n).map(|(_, v)| v.clone());
    for name in PROXY_ENV_NAMES {
        let Some(value) = by_name(name) else {
            continue;
        };
        let trimmed = value.trim();
        if trimmed.is_empty() {
            continue;
        }
        // 协议限 http/https；其余协议（socks5 等）记录但不路由
        let scheme = trimmed.split_once("://").map(|(s, _)| s.to_ascii_lowercase());
        if let Some(s) = &scheme {
            if s != "http" && s != "https" {
                return Pick::Unsupported {
                    value: trimmed.to_string(),
                    scheme: s.clone(),
                };
            }
        }
        // 无 "://" 前缀的裸 host:port 也接受（http:// 语义），清洗后保留
        return Pick::Picked {
            url: trimmed.to_string(),
            source: name.to_string(),
        };
    }
    Pick::None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeResult {
    Reachable,
    /// 端口无监听 / 2s 内未建连
    Unreachable,
    /// 无法解析出 host:port（畸形值）——按不可用降级，绝不 panic
    Unparseable,
}

/// 提取 (host, port) 并对 host:port 做 TCP 探测（2s 超时）。
fn probe(url: &str) -> ProbeResult {
    let normalized = if !url.contains("://") {
        format!("http://{url}")
    } else {
        url.to_string()
    };
    let rest = normalized.split_once("://").map(|(_, r)| r).unwrap_or("");
    let authority = rest.split('/').next().unwrap_or("");
    if authority.is_empty() {
        return ProbeResult::Unparseable;
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse::<u16>().unwrap_or(0)),
        // 无端口：按默认 80 探测（http 代理典型）
        None => (authority.to_string(), 80),
    };
    if port == 0 {
        return ProbeResult::Unparseable;
    }
    let addrs: Vec<_> = match (host.as_str(), port).to_socket_addrs() {
        Ok(v) => v.collect(),
        Err(_) => return ProbeResult::Unparseable,
    };
    use std::net::TcpStream;
    for addr in addrs {
        if TcpStream::connect_timeout(&addr, PROBE_TIMEOUT).is_ok() {
            return ProbeResult::Reachable;
        }
    }
    ProbeResult::Unreachable
}

/// 供启动日志/诊断命令使用：当前环境代理变量的原始取值（含变量名）。
fn read_proxy_env() -> Vec<(String, String)> {
    PROXY_ENV_NAMES
        .iter()
        .filter_map(|n| std::env::var(*n).ok().map(|v| (n.to_string(), v)))
        .collect()
}

/// 启动自检：清洗 + 探测当前环境代理变量，返回最终状态（调用方负责记日志）。
pub fn self_check() -> ProxyStatus {
    match pick_proxy(&read_proxy_env()) {
        Pick::None => ProxyStatus::Absent,
        Pick::Unsupported { value, scheme } => ProxyStatus::UnsupportedScheme {
            raw: value,
            scheme,
        },
        Pick::Picked { url, source } => match probe(&url) {
            ProbeResult::Reachable => ProxyStatus::Reachable { url, source },
            ProbeResult::Unreachable | ProbeResult::Unparseable => {
                ProxyStatus::Unreachable { url, source }
            }
        },
    }
}

/// 子进程环境约定（对应事故 B 段）：任何由本软件 spawn 的子进程都**不继承**
/// 代理变量——既避免把陈旧的"死代理"传播给子进程，也避免子进程误走代理。
/// 纯本地诊断命令（tasklist/PowerShell 等）对网络无依赖，直接剔除即可。
pub fn strip_proxy_env(cmd: &mut std::process::Command) {
    for name in PROXY_ENV_NAMES {
        cmd.env_remove(name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 不真实探网的替身：直接给定各候选的 status
    fn raw(http: &str, https: &str) -> Vec<(String, String)> {
        let mut v: Vec<(String, String)> = Vec::new();
        if !http.is_empty() {
            v.push(("HTTP_PROXY".to_string(), http.to_string()));
        }
        if !https.is_empty() {
            v.push(("HTTPS_PROXY".to_string(), https.to_string()));
        }
        v
    }

    // ── pick_proxy 纯函数（无网络 I/O） ──────────────────────────

    #[test]
    fn absent_when_empty_or_whitespace() {
        assert_eq!(pick_proxy(&[]), Pick::None);
        assert_eq!(pick_proxy(&raw("", "  ")), Pick::None);
    }

    #[test]
    fn leading_space_is_trimmed_not_passed_through() {
        // 事故伴生：`" https://..."` 前导空格被原样透传 → 清洗后必须可解析
        let p = pick_proxy(&raw("", "  http://127.0.0.1:7897  "));
        assert!(
            matches!(p, Pick::Picked { ref url, .. } if url == "http://127.0.0.1:7897"),
            "unexpected: {p:?}"
        );
    }

    #[test]
    fn unsupported_scheme_does_not_panic() {
        let p = pick_proxy(&raw("socks5://127.0.0.1:1080", ""));
        assert!(
            matches!(p, Pick::Unsupported { ref scheme, .. } if scheme == "socks5"),
            "unexpected: {p:?}"
        );
    }

    #[test]
    fn bare_host_port_accepted_as_http() {
        // 无 "://" 前缀的裸 host:port（部分工具这么写）按 http 处理，不 panic
        let p = pick_proxy(&raw("127.0.0.1:9567", ""));
        assert!(matches!(p, Pick::Picked { .. }), "unexpected: {p:?}");
    }

    #[test]
    fn https_proxy_wins_when_both_set() {
        // 优先级：HTTPS_PROXY 先于 HTTP_PROXY
        let p = pick_proxy(&raw("http://127.0.0.1:1", "http://127.0.0.1:7897"));
        match p {
            Pick::Picked { ref source, .. } => assert_eq!(source, "HTTPS_PROXY"),
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn lowercase_https_proxy_counts() {
        let v = vec![("https_proxy".to_string(), "http://127.0.0.1:1".to_string())];
        assert!(matches!(pick_proxy(&v), Pick::Picked { ref source, .. } if source == "https_proxy"));
    }

    // ── probe 确定性（用端口 1：TCP null 端口，任何正常机器上都无监听） ─

    #[test]
    fn malformed_value_is_unparseable_not_panic() {
        assert_eq!(probe("http://"), ProbeResult::Unparseable);
        assert_eq!(probe("http://127.0.0.1:notaport"), ProbeResult::Unparseable);
    }

    #[test]
    fn dead_proxy_port_is_unreachable() {
        // 事故核心场景：变量存在但端口无监听 → Unreachable，调用方据此记录降级诊断。
        // 用 127.0.0.1:1（null 端口，本机恒无监听）保证 CI/任意机器上确定性通过。
        assert_eq!(probe("http://127.0.0.1:1"), ProbeResult::Unreachable);
    }
}
