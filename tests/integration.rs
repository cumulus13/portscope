//! End-to-end tests: they open real sockets in the test process and make
//! sure `portscope` finds them, attributes them to this very process and
//! reports sensible metadata. They run unchanged on Windows, Linux and macOS.

use portscope::model::{ConnState, Exposure, Protocol};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_portscope")
}

#[test]
fn library_finds_own_tcp_listener() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let me = std::process::id();

    let snap = portscope::collect::snapshot().unwrap();
    let rec = snap
        .records
        .iter()
        .find(|r| r.protocol == Protocol::Tcp && r.local.port == port)
        .expect("our listener must be visible");

    assert_eq!(rec.state, Some(ConnState::Listen));
    assert_eq!(rec.local_exposure, Exposure::Loopback);
    assert!(rec.pids.contains(&me), "pids {:?} must contain {me}", rec.pids);
    let proc_ = rec.processes.iter().find(|p| p.pid == me).expect("owner resolved");
    assert!(proc_.resolved);
    assert!(!proc_.name.is_empty());
    assert!(proc_.memory_bytes > 0);
    assert!(proc_.tcp_sockets >= 1);
}

#[test]
fn library_finds_own_udp_socket() {
    let sock = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = sock.local_addr().unwrap().port();
    let snap = portscope::collect::snapshot().unwrap();
    let rec = snap
        .records
        .iter()
        .find(|r| r.protocol == Protocol::Udp && r.local.port == port)
        .expect("our UDP socket must be visible");
    assert!(rec.state.is_none());
    assert!(rec.pids.contains(&std::process::id()));
}

#[test]
fn library_sees_established_connection_on_both_ends() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let client = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let (_server_side, _) = listener.accept().unwrap();
    let client_port = client.local_addr().unwrap().port();

    let snap = portscope::collect::snapshot().unwrap();
    let established: Vec<_> = snap
        .records
        .iter()
        .filter(|r| r.state == Some(ConnState::Established))
        .filter(|r| r.local.port == port || r.local.port == client_port)
        .collect();
    assert!(established.len() >= 2, "expected both ends, got {}", established.len());
}

#[test]
fn cli_json_reports_our_listener() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();

    let out = Command::new(bin()).args(["--format", "json", &port.to_string()]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "stderr: {}", String::from_utf8_lossy(&out.stderr));

    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("valid JSON");
    assert_eq!(v["tool"], "portscope");
    let sockets = v["sockets"].as_array().unwrap();
    assert!(!sockets.is_empty());
    assert_eq!(sockets[0]["local"]["port"], port);
    assert_eq!(sockets[0]["protocol"], "tcp");
    assert_eq!(sockets[0]["state"], "LISTENING");
    assert_eq!(sockets[0]["pids"][0], std::process::id());
    assert!(!v["summary"].is_null());
}

#[test]
fn cli_cards_and_table_render_without_color() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port().to_string();

    for fmt in ["cards", "table", "csv"] {
        let out = Command::new(bin())
            .args(["--format", fmt, "--color", "never", "--no-emoji", &port])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(0), "format {fmt}");
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(text.contains(&port), "format {fmt} must mention the port");
        assert!(!text.contains('\x1b'), "format {fmt} must not contain ANSI escapes");
    }
}

#[test]
fn cli_exit_code_is_one_when_nothing_matches() {
    let port = {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let out = Command::new(bin())
        .args(["--color", "never", "--tcp", "--listening", &port.to_string()])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
}

#[test]
fn cli_usage_errors_exit_with_two() {
    for args in [vec!["99999"], vec!["3100-3000"], vec!["--kill"], vec!["--watch", "0"]] {
        let out = Command::new(bin()).args(&args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "args {args:?}");
    }
}

#[test]
fn cli_help_and_version_work() {
    for flag in ["--help", "--version"] {
        let out = Command::new(bin()).arg(flag).output().unwrap();
        assert_eq!(out.status.code(), Some(0));
        assert!(String::from_utf8_lossy(&out.stdout).contains("portscope"));
    }
}

#[test]
fn fport_alias_behaves_like_portscope() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port().to_string();
    let out = Command::new(env!("CARGO_BIN_EXE_fport")).args(["--format", "csv", &port]).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("protocol,"));
}
