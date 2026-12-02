//! Turns socket records into text: detailed cards, a compact table, JSON, CSV.

use crate::collect::Snapshot;
use crate::model::{ConnState, Exposure, ProcessInfo, Protocol, SocketRecord, Summary};
use crate::style::{palette, Painter, Style};
use crate::units::{
    clock_now, format_local, human_bytes, human_cpu, human_duration, truncate_end, truncate_middle,
};
use serde::Serialize;
use std::fmt::Write as _;
use unicode_width::UnicodeWidthStr;

// ───────────────────────── helpers ─────────────────────────

fn pad(s: &str, width: usize) -> String {
    let w = UnicodeWidthStr::width(s);
    if w >= width {
        s.to_string()
    } else {
        format!("{s}{}", " ".repeat(width - w))
    }
}

/// Color used for a TCP state.
pub fn state_style(s: Option<ConnState>) -> Style {
    match s {
        Some(ConnState::Listen) => Style::new().fg(46).bold(),
        Some(ConnState::Established) => Style::new().fg(39).bold(),
        Some(ConnState::SynSent | ConnState::SynReceived) => Style::new().fg(226),
        Some(ConnState::CloseWait) => Style::new().fg(208).bold(),
        Some(ConnState::FinWait1 | ConnState::FinWait2 | ConnState::Closing | ConnState::LastAck) => {
            Style::new().fg(177)
        }
        Some(ConnState::TimeWait) => Style::new().fg(244),
        Some(ConnState::Closed | ConnState::DeleteTcb | ConnState::Unknown) => Style::new().fg(196),
        None => Style::new().fg(171),
    }
}

fn state_dot(p: &Painter, s: Option<ConnState>) -> &'static str {
    match s {
        Some(ConnState::Listen) => p.icon("🟢", "o"),
        Some(ConnState::Established) => p.icon("🔵", "o"),
        Some(ConnState::SynSent | ConnState::SynReceived) => p.icon("🟡", "o"),
        Some(ConnState::CloseWait) => p.icon("🟠", "o"),
        Some(ConnState::FinWait1 | ConnState::FinWait2 | ConnState::Closing | ConnState::LastAck) => {
            p.icon("🟣", "o")
        }
        Some(ConnState::TimeWait) => p.icon("⚪", "o"),
        Some(_) => p.icon("🔴", "o"),
        None => p.icon("🟣", "o"),
    }
}

fn proto_style(proto: Protocol) -> Style {
    match proto {
        Protocol::Tcp => palette::TCP,
        Protocol::Udp => palette::UDP,
    }
}

fn exposure_style(e: Exposure) -> Style {
    match e {
        Exposure::Loopback => palette::GOOD,
        Exposure::AllInterfaces => palette::WARN,
        Exposure::Private => palette::INFO,
        Exposure::Public => palette::BAD,
        Exposure::Multicast => palette::MUTED,
    }
}

fn exposure_short(e: Exposure) -> &'static str {
    match e {
        Exposure::Loopback => "LOOPBACK",
        Exposure::AllInterfaces => "ALL-IF",
        Exposure::Private => "LAN",
        Exposure::Public => "PUBLIC",
        Exposure::Multicast => "MCAST",
    }
}

fn exposure_long(e: Exposure) -> &'static str {
    match e {
        Exposure::Loopback => "loopback only: invisible to other machines",
        Exposure::AllInterfaces => "ALL interfaces: reachable from every network this host is on",
        Exposure::Private => "private / LAN address: reachable from the local network",
        Exposure::Public => "public address: reachable over the internet",
        Exposure::Multicast => "multicast / broadcast address",
    }
}

fn state_text(r: &SocketRecord) -> &'static str {
    match r.state {
        Some(s) => s.as_str(),
        None => "BOUND",
    }
}

fn has_peer(r: &SocketRecord) -> bool {
    match (r.remote, r.state) {
        (Some(e), Some(s)) => s != ConnState::Listen && e.port != 0,
        _ => false,
    }
}

fn quote_arg(a: &str) -> String {
    if a.is_empty() || a.contains(char::is_whitespace) {
        format!("\"{a}\"")
    } else {
        a.to_string()
    }
}

fn join_cmd(cmd: &[String]) -> String {
    cmd.iter().map(|a| quote_arg(a)).collect::<Vec<_>>().join(" ")
}

// ───────────────────────── banner & summary ─────────────────────────

/// Top line printed before human-readable output.
pub fn render_banner(snap: &Snapshot, p: &Painter) -> String {
    format!(
        "{} {} {}  {}  {}  {}\n",
        p.icon("🔭", ">>"),
        p.paint("portscope", palette::TITLE),
        p.paint(&format!("v{}", env!("CARGO_PKG_VERSION")), palette::MUTED),
        p.paint(&clock_now(), palette::TIME),
        p.paint(&snap.host, palette::USER),
        p.paint(&format!("{} · {}", snap.os, snap.arch), palette::MUTED),
    )
}

/// Footer with aggregate numbers and hints.
pub fn render_summary(s: &Summary, snap: &Snapshot, hidden: usize, p: &Painter) -> String {
    let mut out = String::new();
    let rule = p.paint(&"─".repeat(78), palette::FRAME);
    let n = |v: usize, st: Style| p.paint(&v.to_string(), st);
    let _ = writeln!(out, "{rule}");
    let _ = writeln!(
        out,
        "{} {}  {} sockets · {} TCP · {} UDP · IPv4 {} · IPv6 {}",
        p.icon("📊", "#"),
        p.paint("Summary", palette::TITLE),
        n(s.total, palette::PORT),
        n(s.tcp, palette::TCP),
        n(s.udp, palette::UDP),
        n(s.ipv4, palette::MUTED),
        n(s.ipv6, palette::MUTED),
    );
    let _ = writeln!(
        out,
        "   {} {} listening · {} {} established · {} {} closing · {} {} processes",
        p.icon("🟢", "o"),
        n(s.listening, palette::GOOD),
        p.icon("🔵", "o"),
        n(s.established, palette::INFO),
        p.icon("⚪", "o"),
        n(s.closing, palette::MUTED),
        p.icon("🧬", "@"),
        n(s.unique_processes, palette::PID),
    );
    let exposed_style = if s.exposed_listeners > 0 { palette::WARN } else { palette::GOOD };
    let _ = writeln!(
        out,
        "   {} {} exposed on all interfaces · {} {} public peers · {} {} without visible owner",
        p.icon("🌍", "!"),
        n(s.exposed_listeners, exposed_style),
        p.icon("📡", "~"),
        n(s.public_peers, palette::BAD),
        p.icon("🙈", "?"),
        n(s.without_owner, palette::MUTED),
    );
    let privilege = match snap.elevated {
        Some(true) => "elevated (root)",
        Some(false) => "standard user",
        None => "privilege unknown",
    };
    let _ = writeln!(
        out,
        "   {} {} ms · {}",
        p.icon("⚡", "*"),
        p.paint(&snap.elapsed.as_millis().to_string(), palette::TIME),
        p.paint(privilege, palette::MUTED),
    );
    if hidden > 0 {
        let _ = writeln!(
            out,
            "   {} {} more socket(s) not shown (--limit)",
            p.icon("✂️ ", "-"),
            p.paint(&hidden.to_string(), palette::WARN)
        );
    }
    if s.without_owner > 0 {
        let advice = match snap.elevated {
            Some(false) => "re-run with sudo to see processes owned by other users",
            Some(true) => "these are usually closing connections or kernel-owned sockets",
            None => "run from an elevated (Administrator) terminal for full process details",
        };
        let _ = writeln!(out, "   {} {}", p.icon("💡", "i"), p.paint(advice, palette::MUTED));
    }
    out
}

// ───────────────────────── cards ─────────────────────────

fn row(out: &mut String, p: &Painter, icon: &str, label: &str, value: &str) {
    let _ = writeln!(
        out,
        "{} {} {} {}",
        p.paint("│", palette::FRAME),
        pad(icon, 2),
        p.paint(&pad(label, 11), palette::LABEL),
        value
    );
}

fn process_rows(out: &mut String, p: &Painter, proc_: &ProcessInfo) {
    let head = format!(
        "{} {} {} {}",
        p.paint("├─", palette::FRAME),
        p.icon("🧬", "@"),
        p.paint(&proc_.pid.to_string(), palette::PID),
        p.paint(&proc_.name, palette::PROC),
    );
    let _ = writeln!(out, "{head}");

    if !proc_.resolved {
        row(
            out,
            p,
            p.icon("🙈", "?"),
            "Details",
            &p.paint(
                "unavailable: process exited or access denied (try sudo / Administrator)",
                palette::MUTED,
            ),
        );
        return;
    }

    let missing = p.paint("— (not readable)", palette::MUTED);
    row(
        out,
        p,
        p.icon("📦", "E"),
        "Executable",
        &proc_.exe.as_deref().map(|e| p.paint(e, palette::PATH)).unwrap_or_else(|| missing.clone()),
    );
    let cmd = join_cmd(&proc_.cmd);
    row(
        out,
        p,
        p.icon("📜", ">"),
        "Command",
        &if cmd.is_empty() { missing.clone() } else { p.paint(&cmd, palette::CMD) },
    );
    row(
        out,
        p,
        p.icon("📁", "D"),
        "Work dir",
        &proc_.cwd.as_deref().map(|c| p.paint(c, palette::PATH)).unwrap_or_else(|| missing.clone()),
    );
    row(
        out,
        p,
        p.icon("👤", "U"),
        "User",
        &proc_.user.as_deref().map(|u| p.paint(u, palette::USER)).unwrap_or_else(|| missing.clone()),
    );
    let chain = if proc_.ancestors.is_empty() {
        p.paint("— (no parent / root process)", palette::MUTED)
    } else {
        proc_
            .ancestors
            .iter()
            .map(|a| {
                format!("{} ({})", p.paint(&a.name, palette::PROC), p.paint(&a.pid.to_string(), palette::PID))
            })
            .collect::<Vec<_>>()
            .join(&p.paint(" ← ", palette::MUTED))
    };
    row(out, p, p.icon("👪", "P"), "Parents", &chain);
    let started = match proc_.start_time {
        Some(ts) => format!(
            "{}  ({} ago)",
            p.paint(&format_local(ts), palette::TIME),
            p.paint(&human_duration(proc_.run_time_secs), palette::TIME)
        ),
        None => missing.clone(),
    };
    row(out, p, p.icon("🕒", "T"), "Started", &started);
    row(
        out,
        p,
        p.icon("🧠", "M"),
        "Memory",
        &format!(
            "{} resident · {} virtual",
            p.paint(&human_bytes(proc_.memory_bytes), palette::MEM),
            p.paint(&human_bytes(proc_.virtual_memory_bytes), palette::MEM)
        ),
    );
    row(
        out,
        p,
        p.icon("🔥", "C"),
        "CPU time",
        &format!(
            "{} · status {}",
            p.paint(&human_cpu(proc_.cpu_time_ms), palette::TIME),
            p.paint(&proc_.status, palette::INFO)
        ),
    );
    row(
        out,
        p,
        p.icon("🔗", "S"),
        "Sockets",
        &format!(
            "{} TCP + {} UDP owned by this process",
            p.paint(&proc_.tcp_sockets.to_string(), palette::TCP),
            p.paint(&proc_.udp_sockets.to_string(), palette::UDP)
        ),
    );
}

fn card(out: &mut String, p: &Painter, r: &SocketRecord) {
    let remote_txt = if has_peer(r) {
        format!(
            " {} {}",
            p.paint("→", palette::MUTED),
            p.paint(&r.remote.map(|e| e.display()).unwrap_or_default(), palette::ADDR)
        )
    } else {
        String::new()
    };
    let local_full = r.local.display();
    let split = local_full.rfind(':').map(|i| i + 1).unwrap_or(0);
    let (addr_part, port_part) = local_full.split_at(split);
    let _ = writeln!(
        out,
        "{} {} {} {}{}{}  {}",
        p.paint("┌─", palette::FRAME),
        state_dot(p, r.state),
        p.paint(r.protocol.as_str(), proto_style(r.protocol)),
        p.paint(addr_part, palette::ADDR),
        p.paint(port_part, palette::PORT),
        remote_txt,
        p.paint(state_text(r), state_style(r.state)),
    );

    row(
        out,
        p,
        p.icon("🌍", "!"),
        "Exposure",
        &p.paint(exposure_long(r.local_exposure), exposure_style(r.local_exposure)),
    );
    if has_peer(r) {
        if let (Some(rem), Some(exp)) = (r.remote, r.remote_exposure) {
            row(
                out,
                p,
                p.icon("📡", "~"),
                "Peer",
                &format!(
                    "{}  {}",
                    p.paint(&rem.display(), palette::ADDR),
                    p.paint(exposure_long(exp), exposure_style(exp))
                ),
            );
        }
    }
    if let Some(s) = r.state {
        row(
            out,
            p,
            p.icon("🚦", "-"),
            "State",
            &format!(
                "{}  {}",
                p.paint(s.as_str(), state_style(r.state)),
                p.paint(s.explain(), palette::MUTED)
            ),
        );
    }
    let svc = match (&r.service, &r.service_description) {
        (Some(n), Some(d)) => {
            format!("{} {}", p.paint(n, palette::SERVICE), p.paint(&format!("— {d}"), palette::MUTED))
        }
        _ => p.paint("no well-known service registered for this port", palette::MUTED),
    };
    row(out, p, p.icon("🔖", "#"), "Service", &svc);
    row(
        out,
        p,
        p.icon("🧭", "<"),
        "Family",
        &format!(
            "{} · {} · port is {}",
            p.paint(r.ip_version.as_str(), palette::INFO),
            p.paint(r.protocol.as_str(), proto_style(r.protocol)),
            p.paint(r.port_class.label(), palette::MUTED)
        ),
    );
    if let (Some(inode), Some(uid)) = (r.inode, r.socket_uid) {
        row(
            out,
            p,
            p.icon("🐧", "L"),
            "Kernel",
            &p.paint(&format!("socket inode {inode} · socket uid {uid}"), palette::MUTED),
        );
    }

    if r.processes.is_empty() {
        let note = if r.pids.contains(&0) || r.pids.is_empty() {
            "no visible owner: closing connection, kernel-owned, or permission denied"
        } else {
            "owner could not be resolved"
        };
        let _ = writeln!(
            out,
            "{} {} {}",
            p.paint("├─", palette::FRAME),
            p.icon("🙈", "?"),
            p.paint(note, palette::MUTED)
        );
    }
    for proc_ in &r.processes {
        process_rows(out, p, proc_);
    }
    let _ = writeln!(
        out,
        "{}",
        p.paint(
            "└────────────────────────────────────────────────────────────────────────────",
            palette::FRAME
        )
    );
}

/// Detailed, one-card-per-socket view.
pub fn render_cards(records: &[SocketRecord], p: &Painter) -> String {
    let mut out = String::new();
    for r in records {
        card(&mut out, p, r);
        out.push('\n');
    }
    out
}

// ───────────────────────── table ─────────────────────────

struct Cell {
    segs: Vec<(String, Style)>,
}

impl Cell {
    fn one(text: impl Into<String>, style: Style) -> Self {
        Cell { segs: vec![(text.into(), style)] }
    }
    fn width(&self) -> usize {
        self.segs.iter().map(|(t, _)| UnicodeWidthStr::width(t.as_str())).sum()
    }
    fn render(&self, p: &Painter, width: usize) -> String {
        let mut s = String::new();
        for (t, st) in &self.segs {
            s.push_str(&p.paint(t, *st));
        }
        let w = self.width();
        if w < width {
            s.push_str(&" ".repeat(width - w));
        }
        s
    }
}

fn endpoint_cell(addr_port: &str, addr_style: Style) -> Cell {
    match addr_port.rfind(':') {
        Some(i) => Cell {
            segs: vec![
                (addr_port[..=i].to_string(), addr_style),
                (addr_port[i + 1..].to_string(), palette::PORT),
            ],
        },
        None => Cell::one(addr_port, addr_style),
    }
}

/// Compact table view; `wide` adds user, memory, uptime and executable.
pub fn render_table(records: &[SocketRecord], p: &Painter, wide: bool) -> String {
    let mut headers: Vec<&str> =
        vec!["", "PROTO", "LOCAL ADDRESS", "REMOTE ADDRESS", "STATE", "SCOPE", "PID", "PROCESS", "SERVICE"];
    if wide {
        headers.extend(["USER", "MEMORY", "UPTIME", "EXECUTABLE"]);
    }

    let mut rows: Vec<Vec<Cell>> = Vec::with_capacity(records.len());
    for r in records {
        let first = r.processes.first();
        let scope_exp =
            if has_peer(r) { r.remote_exposure.unwrap_or(r.local_exposure) } else { r.local_exposure };

        let remote_cell = if has_peer(r) {
            endpoint_cell(&r.remote.map(|e| e.display()).unwrap_or_default(), palette::ADDR)
        } else {
            Cell::one("*:*", palette::MUTED)
        };
        let pid_cell = match r.pids.iter().find(|x| **x != 0) {
            Some(pid) => {
                let extra = r.pids.iter().filter(|x| **x != 0).count().saturating_sub(1);
                let txt = if extra > 0 { format!("{pid} +{extra}") } else { pid.to_string() };
                Cell::one(txt, palette::PID)
            }
            None => Cell::one("-", palette::MUTED),
        };
        let proc_cell = match first {
            Some(pr) => Cell::one(truncate_end(&pr.name, 28), palette::PROC),
            None => Cell::one("-", palette::MUTED),
        };
        let svc_cell = match &r.service {
            Some(s) => Cell::one(s.clone(), palette::SERVICE),
            None => Cell::one("-", palette::MUTED),
        };

        let mut cells = vec![
            Cell::one(state_dot(p, r.state), Style::new()),
            Cell::one(r.protocol.as_str(), proto_style(r.protocol)),
            endpoint_cell(&r.local.display(), palette::ADDR),
            remote_cell,
            Cell::one(state_text(r), state_style(r.state)),
            Cell::one(exposure_short(scope_exp), exposure_style(scope_exp)),
            pid_cell,
            proc_cell,
            svc_cell,
        ];
        if wide {
            cells.push(match first.and_then(|x| x.user.clone()) {
                Some(u) => Cell::one(truncate_end(&u, 20), palette::USER),
                None => Cell::one("-", palette::MUTED),
            });
            cells.push(match first {
                Some(pr) if pr.resolved => Cell::one(human_bytes(pr.memory_bytes), palette::MEM),
                _ => Cell::one("-", palette::MUTED),
            });
            cells.push(match first {
                Some(pr) if pr.resolved && pr.start_time.is_some() => {
                    Cell::one(human_duration(pr.run_time_secs), palette::TIME)
                }
                _ => Cell::one("-", palette::MUTED),
            });
            cells.push(match first.and_then(|x| x.exe.clone()) {
                Some(e) => Cell::one(truncate_middle(&e, 56), palette::PATH),
                None => Cell::one("-", palette::MUTED),
            });
        }
        rows.push(cells);
    }

    let mut widths: Vec<usize> = headers.iter().map(|h| UnicodeWidthStr::width(*h)).collect();
    for row in &rows {
        for (i, c) in row.iter().enumerate() {
            widths[i] = widths[i].max(c.width());
        }
    }
    widths[0] = widths[0].max(2);

    let mut out = String::new();
    let head: Vec<String> = headers
        .iter()
        .enumerate()
        .map(|(i, h)| {
            let text = pad(h, widths[i]);
            if h.is_empty() {
                text
            } else {
                // underline only the label, not the padding
                let label = p.paint(h, palette::HEADER);
                let fill = widths[i].saturating_sub(UnicodeWidthStr::width(*h));
                format!("{label}{}", " ".repeat(fill))
            }
        })
        .collect();
    let _ = writeln!(out, "{}", head.join("  ").trim_end());
    for row in &rows {
        let line: Vec<String> = row.iter().enumerate().map(|(i, c)| c.render(p, widths[i])).collect();
        let _ = writeln!(out, "{}", line.join("  ").trim_end());
    }
    out
}

// ───────────────────────── json / csv ─────────────────────────

#[derive(Serialize)]
struct Report<'a> {
    tool: &'static str,
    version: &'static str,
    generated_at: i64,
    host: &'a str,
    os: &'a str,
    arch: &'a str,
    elevated: Option<bool>,
    elapsed_ms: u128,
    summary: &'a Summary,
    sockets: &'a [SocketRecord],
}

/// Machine-readable report (pretty-printed JSON).
pub fn render_json(
    records: &[SocketRecord],
    summary: &Summary,
    snap: &Snapshot,
) -> crate::error::Result<String> {
    let report = Report {
        tool: "portscope",
        version: env!("CARGO_PKG_VERSION"),
        generated_at: snap.generated_at,
        host: &snap.host,
        os: &snap.os,
        arch: &snap.arch,
        elevated: snap.elevated,
        elapsed_ms: snap.elapsed.as_millis(),
        summary,
        sockets: records,
    };
    serde_json::to_string_pretty(&report).map_err(|e| crate::error::Error::System(e.to_string()))
}

fn csv_field(s: &str) -> String {
    if s.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// One CSV row per socket (first owning process).
pub fn render_csv(records: &[SocketRecord]) -> String {
    let mut out = String::from(
        "protocol,ip_version,local_address,local_port,remote_address,remote_port,state,scope,service,pid,process,user,exe,cmdline,memory_bytes,start_time\n",
    );
    for r in records {
        let pr = r.processes.first();
        let fields = [
            r.protocol.as_str().to_string(),
            r.ip_version.as_str().to_string(),
            r.local.addr.to_string(),
            r.local.port.to_string(),
            r.remote.map(|e| e.addr.to_string()).unwrap_or_default(),
            r.remote.map(|e| e.port.to_string()).unwrap_or_default(),
            r.state.map(|s| s.as_str().to_string()).unwrap_or_default(),
            exposure_short(r.local_exposure).to_string(),
            r.service.clone().unwrap_or_default(),
            r.pids.first().map(|p| p.to_string()).unwrap_or_default(),
            pr.map(|x| x.name.clone()).unwrap_or_default(),
            pr.and_then(|x| x.user.clone()).unwrap_or_default(),
            pr.and_then(|x| x.exe.clone()).unwrap_or_default(),
            pr.map(|x| join_cmd(&x.cmd)).unwrap_or_default(),
            pr.map(|x| x.memory_bytes.to_string()).unwrap_or_default(),
            pr.and_then(|x| x.start_time).map(|t| t.to_string()).unwrap_or_default(),
        ];
        let line: Vec<String> = fields.iter().map(|f| csv_field(f)).collect();
        out.push_str(&line.join(","));
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{classify, Endpoint, IpVersion, PortClass};

    fn sample() -> SocketRecord {
        let a = "0.0.0.0".parse().unwrap();
        let mut pr = ProcessInfo::unresolved(15564);
        pr.name = "python.exe".into();
        pr.resolved = true;
        pr.exe = Some("C:\\Python\\python.exe".into());
        pr.cmd = vec!["python.exe".into(), "-m".into(), "http.server".into(), "my dir".into()];
        pr.user = Some("hadi".into());
        SocketRecord {
            protocol: Protocol::Tcp,
            ip_version: IpVersion::V4,
            local: Endpoint { addr: a, port: 23054 },
            remote: Some(Endpoint { addr: a, port: 0 }),
            state: Some(ConnState::Listen),
            local_exposure: classify(a),
            remote_exposure: None,
            port_class: PortClass::of(23054),
            service: None,
            service_description: None,
            pids: vec![15564],
            processes: vec![pr],
            inode: None,
            socket_uid: None,
        }
    }

    #[test]
    fn plain_card_has_key_facts() {
        let p = Painter::new(false, false);
        let s = render_cards(&[sample()], &p);
        for needle in
            ["TCP", "0.0.0.0:23054", "LISTENING", "15564", "python.exe", "ALL interfaces", "\"my dir\""]
        {
            assert!(s.contains(needle), "missing {needle} in:\n{s}");
        }
        assert!(!s.contains('\x1b'));
    }

    #[test]
    fn colored_output_contains_escapes() {
        let p = Painter::new(true, true);
        assert!(render_cards(&[sample()], &p).contains("\x1b[38;5;"));
    }

    #[test]
    fn table_aligns_rows() {
        let p = Painter::new(false, false);
        let t = render_table(&[sample(), sample()], &p, true);
        let lines: Vec<&str> = t.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains("LOCAL ADDRESS"));
        assert!(lines[1].contains("23054"));
    }

    #[test]
    fn csv_escapes() {
        assert_eq!(csv_field("a,b"), "\"a,b\"");
        assert_eq!(csv_field("say \"hi\""), "\"say \"\"hi\"\"\"");
        let csv = render_csv(&[sample()]);
        assert!(csv.lines().count() == 2);
        assert!(csv.contains("python.exe"));
    }
}
