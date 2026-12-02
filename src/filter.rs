//! Query selectors and the socket filter.
//!
//! A *selector* is one positional argument (`8080`, `3000-3100`, `pid:42`,
//! `nginx`, ...). Several selectors are OR-ed together; they are then AND-ed
//! with the flag-based restrictions (`--tcp`, `--listening`, ...).

use crate::model::{ConnState, IpVersion, Protocol, SocketRecord};
use std::net::IpAddr;

/// One parsed positional argument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Selector {
    /// A single local port.
    Port(u16),
    /// An inclusive port range.
    PortRange(u16, u16),
    /// An owning process id.
    Pid(u32),
    /// Case-insensitive substring of the process name or executable path.
    Name(String),
    /// Case-insensitive substring of the command line.
    Cmd(String),
    /// Owning user (case-insensitive substring).
    User(String),
    /// Local or remote IP address.
    Addr(IpAddr),
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    if s.len() >= prefix.len() && s[..prefix.len()].eq_ignore_ascii_case(prefix) {
        Some(&s[prefix.len()..])
    } else {
        None
    }
}

fn parse_port_or_range(s: &str) -> Result<Selector, String> {
    if let Some((a, b)) = s.split_once('-') {
        let lo: u16 = a.trim().parse().map_err(|_| format!("invalid port '{a}' in range '{s}'"))?;
        let hi: u16 = b.trim().parse().map_err(|_| format!("invalid port '{b}' in range '{s}'"))?;
        if lo > hi {
            return Err(format!("range '{s}' is reversed (start is greater than end)"));
        }
        return Ok(if lo == hi { Selector::Port(lo) } else { Selector::PortRange(lo, hi) });
    }
    s.trim().parse::<u16>().map(Selector::Port).map_err(|_| format!("'{s}' is not a valid port (0-65535)"))
}

/// Parse one positional argument. Used directly as a clap `value_parser`.
pub fn parse_selector(raw: &str) -> Result<Selector, String> {
    let s = raw.trim();
    if s.is_empty() {
        return Err("empty query".to_string());
    }
    if let Some(rest) = strip_prefix_ci(s, "pid:") {
        return rest
            .trim()
            .parse::<u32>()
            .map(Selector::Pid)
            .map_err(|_| format!("'{rest}' is not a valid process id"));
    }
    if let Some(rest) = strip_prefix_ci(s, "name:") {
        return non_empty(rest, "name").map(|v| Selector::Name(v.to_lowercase()));
    }
    if let Some(rest) = strip_prefix_ci(s, "cmd:") {
        return non_empty(rest, "cmd").map(|v| Selector::Cmd(v.to_lowercase()));
    }
    if let Some(rest) = strip_prefix_ci(s, "user:") {
        return non_empty(rest, "user").map(|v| Selector::User(v.to_lowercase()));
    }
    for prefix in ["addr:", "ip:"] {
        if let Some(rest) = strip_prefix_ci(s, prefix) {
            let cleaned = rest.trim().trim_start_matches('[').trim_end_matches(']');
            return cleaned
                .parse::<IpAddr>()
                .map(Selector::Addr)
                .map_err(|_| format!("'{rest}' is not a valid IP address"));
        }
    }
    if let Some(rest) = s.strip_prefix(':') {
        return parse_port_or_range(rest);
    }
    if s.chars().all(|c| c.is_ascii_digit() || c == '-') && s.chars().any(|c| c.is_ascii_digit()) {
        return parse_port_or_range(s);
    }
    if let Ok(ip) = s.trim_start_matches('[').trim_end_matches(']').parse::<IpAddr>() {
        return Ok(Selector::Addr(ip));
    }
    Ok(Selector::Name(s.to_lowercase()))
}

fn non_empty<'a>(v: &'a str, what: &str) -> Result<&'a str, String> {
    let t = v.trim();
    if t.is_empty() {
        Err(format!("'{what}:' needs a value"))
    } else {
        Ok(t)
    }
}

impl Selector {
    /// Does this selector match the record?
    pub fn matches(&self, r: &SocketRecord, include_remote: bool) -> bool {
        match self {
            Selector::Port(p) => {
                r.local.port == *p || (include_remote && r.remote.is_some_and(|e| e.port == *p))
            }
            Selector::PortRange(lo, hi) => {
                let hit = |p: u16| (*lo..=*hi).contains(&p);
                hit(r.local.port) || (include_remote && r.remote.is_some_and(|e| hit(e.port)))
            }
            Selector::Pid(pid) => r.pids.contains(pid),
            Selector::Name(needle) => r.processes.iter().any(|p| {
                p.name.to_lowercase().contains(needle)
                    || p.exe.as_deref().is_some_and(|e| e.to_lowercase().contains(needle))
            }),
            Selector::Cmd(needle) => {
                r.processes.iter().any(|p| p.cmd.join(" ").to_lowercase().contains(needle))
            }
            Selector::User(needle) => r
                .processes
                .iter()
                .any(|p| p.user.as_deref().is_some_and(|u| u.to_lowercase().contains(needle))),
            Selector::Addr(ip) => r.local.addr == *ip || r.remote.is_some_and(|e| e.addr == *ip),
        }
    }
}

/// Flag-based restrictions plus the selectors.
#[derive(Debug, Clone, Default)]
pub struct Filter {
    /// OR-ed positional selectors; empty means "everything".
    pub selectors: Vec<Selector>,
    /// Only TCP (if neither `tcp` nor `udp` is set, both are shown).
    pub tcp: bool,
    /// Only UDP.
    pub udp: bool,
    /// Only IPv4.
    pub ipv4: bool,
    /// Only IPv6.
    pub ipv6: bool,
    /// Listening TCP sockets and bound UDP sockets.
    pub listening: bool,
    /// Established TCP connections.
    pub established: bool,
    /// Explicit TCP states.
    pub states: Vec<ConnState>,
    /// Port selectors also match the *remote* port.
    pub include_remote: bool,
}

impl Filter {
    /// `true` when the record passes every restriction.
    pub fn matches(&self, r: &SocketRecord) -> bool {
        if (self.tcp || self.udp)
            && !((self.tcp && r.protocol == Protocol::Tcp) || (self.udp && r.protocol == Protocol::Udp))
        {
            return false;
        }
        if (self.ipv4 || self.ipv6)
            && !((self.ipv4 && r.ip_version == IpVersion::V4) || (self.ipv6 && r.ip_version == IpVersion::V6))
        {
            return false;
        }
        if self.listening || self.established || !self.states.is_empty() {
            let ok = (self.listening && r.is_listening())
                || (self.established && r.state == Some(ConnState::Established))
                || r.state.is_some_and(|s| self.states.contains(&s));
            if !ok {
                return false;
            }
        }
        if !self.selectors.is_empty() && !self.selectors.iter().any(|s| s.matches(r, self.include_remote)) {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{classify, Endpoint, PortClass, ProcessInfo};

    fn rec(
        proto: Protocol,
        local: (&str, u16),
        remote: Option<(&str, u16)>,
        state: Option<ConnState>,
    ) -> SocketRecord {
        let l: IpAddr = local.0.parse().unwrap();
        SocketRecord {
            protocol: proto,
            ip_version: IpVersion::of(l),
            local: Endpoint { addr: l, port: local.1 },
            remote: remote.map(|(a, p)| Endpoint { addr: a.parse().unwrap(), port: p }),
            state,
            local_exposure: classify(l),
            remote_exposure: None,
            port_class: PortClass::of(local.1),
            service: None,
            service_description: None,
            pids: vec![42],
            processes: vec![{
                let mut p = ProcessInfo::unresolved(42);
                p.name = "Nginx.exe".into();
                p.user = Some("Hadi".into());
                p.cmd = vec!["nginx".into(), "-g".into(), "daemon off;".into()];
                p
            }],
            inode: None,
            socket_uid: None,
        }
    }

    #[test]
    fn parses_selectors() {
        assert_eq!(parse_selector("8080"), Ok(Selector::Port(8080)));
        assert_eq!(parse_selector(":8080"), Ok(Selector::Port(8080)));
        assert_eq!(parse_selector("3000-3100"), Ok(Selector::PortRange(3000, 3100)));
        assert_eq!(parse_selector("5-5"), Ok(Selector::Port(5)));
        assert_eq!(parse_selector("pid:1234"), Ok(Selector::Pid(1234)));
        assert_eq!(parse_selector("PID:7"), Ok(Selector::Pid(7)));
        assert_eq!(parse_selector("nginx"), Ok(Selector::Name("nginx".into())));
        assert_eq!(parse_selector("name:Python"), Ok(Selector::Name("python".into())));
        assert_eq!(parse_selector("cmd:http.server"), Ok(Selector::Cmd("http.server".into())));
        assert_eq!(parse_selector("user:Hadi"), Ok(Selector::User("hadi".into())));
        assert_eq!(parse_selector("127.0.0.1"), Ok(Selector::Addr("127.0.0.1".parse().unwrap())));
        assert_eq!(parse_selector("addr:[::1]"), Ok(Selector::Addr("::1".parse().unwrap())));
    }

    #[test]
    fn rejects_bad_selectors() {
        assert!(parse_selector("").is_err());
        assert!(parse_selector("70000").is_err());
        assert!(parse_selector("3100-3000").is_err());
        assert!(parse_selector("pid:abc").is_err());
        assert!(parse_selector("name:").is_err());
        assert!(parse_selector("addr:nope").is_err());
    }

    #[test]
    fn selector_matching() {
        let r = rec(Protocol::Tcp, ("0.0.0.0", 8080), Some(("1.1.1.1", 443)), Some(ConnState::Established));
        assert!(Selector::Port(8080).matches(&r, false));
        assert!(!Selector::Port(443).matches(&r, false));
        assert!(Selector::Port(443).matches(&r, true));
        assert!(Selector::PortRange(8000, 8100).matches(&r, false));
        assert!(Selector::Pid(42).matches(&r, false));
        assert!(Selector::Name("nginx".into()).matches(&r, false));
        assert!(Selector::Cmd("daemon off".into()).matches(&r, false));
        assert!(Selector::User("had".into()).matches(&r, false));
        assert!(Selector::Addr("1.1.1.1".parse().unwrap()).matches(&r, false));
    }

    #[test]
    fn flag_filters() {
        let listen = rec(Protocol::Tcp, ("0.0.0.0", 80), None, Some(ConnState::Listen));
        let est =
            rec(Protocol::Tcp, ("10.0.0.2", 50000), Some(("8.8.8.8", 443)), Some(ConnState::Established));
        let udp = rec(Protocol::Udp, ("::", 5353), None, None);

        let f = Filter { tcp: true, ..Default::default() };
        assert!(f.matches(&listen) && f.matches(&est) && !f.matches(&udp));

        let f = Filter { udp: true, ipv6: true, ..Default::default() };
        assert!(f.matches(&udp) && !f.matches(&listen));

        let f = Filter { listening: true, ..Default::default() };
        assert!(f.matches(&listen) && f.matches(&udp) && !f.matches(&est));

        let f = Filter { established: true, ..Default::default() };
        assert!(f.matches(&est) && !f.matches(&listen) && !f.matches(&udp));

        let f = Filter { states: vec![ConnState::Listen], ..Default::default() };
        assert!(f.matches(&listen) && !f.matches(&est) && !f.matches(&udp));

        let f = Filter { selectors: vec![Selector::Port(80), Selector::Port(5353)], ..Default::default() };
        assert!(f.matches(&listen) && f.matches(&udp) && !f.matches(&est));
    }
}
