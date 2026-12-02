//! Plain data types describing sockets, endpoints and owning processes.
//!
//! Everything here is `Serialize` so the exact same structures drive the
//! `--format json` output.

use serde::Serialize;
use std::net::{IpAddr, Ipv4Addr};

/// Transport protocol of a socket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    /// Transmission Control Protocol.
    Tcp,
    /// User Datagram Protocol.
    Udp,
}

impl Protocol {
    /// Upper-case display name (`TCP` / `UDP`).
    pub fn as_str(self) -> &'static str {
        match self {
            Protocol::Tcp => "TCP",
            Protocol::Udp => "UDP",
        }
    }
}

/// IP version of the local address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum IpVersion {
    /// IPv4.
    #[serde(rename = "ipv4")]
    V4,
    /// IPv6.
    #[serde(rename = "ipv6")]
    V6,
}

impl IpVersion {
    /// Derive the version from an address.
    pub fn of(addr: IpAddr) -> Self {
        if addr.is_ipv4() {
            IpVersion::V4
        } else {
            IpVersion::V6
        }
    }

    /// Display name (`IPv4` / `IPv6`).
    pub fn as_str(self) -> &'static str {
        match self {
            IpVersion::V4 => "IPv4",
            IpVersion::V6 => "IPv6",
        }
    }
}

/// TCP connection state (mirrors the kernel state machine).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConnState {
    /// No connection.
    Closed,
    /// Waiting for incoming connections.
    Listen,
    /// SYN sent, waiting for the peer.
    SynSent,
    /// SYN received, waiting for the final ACK.
    SynReceived,
    /// Connection is open.
    Established,
    /// Local side closed, waiting for ACK.
    FinWait1,
    /// Local FIN acknowledged, waiting for the peer FIN.
    FinWait2,
    /// Peer closed, local application has not yet.
    CloseWait,
    /// Both sides closing simultaneously.
    Closing,
    /// Waiting for the last ACK after closing.
    LastAck,
    /// Waiting out the 2*MSL timer.
    TimeWait,
    /// Windows-only: TCB is being deleted.
    DeleteTcb,
    /// The OS reported a state we do not know.
    Unknown,
}

impl ConnState {
    /// Canonical upper-case name, identical to `netstat` where possible.
    pub fn as_str(self) -> &'static str {
        match self {
            ConnState::Closed => "CLOSED",
            ConnState::Listen => "LISTENING",
            ConnState::SynSent => "SYN_SENT",
            ConnState::SynReceived => "SYN_RECEIVED",
            ConnState::Established => "ESTABLISHED",
            ConnState::FinWait1 => "FIN_WAIT_1",
            ConnState::FinWait2 => "FIN_WAIT_2",
            ConnState::CloseWait => "CLOSE_WAIT",
            ConnState::Closing => "CLOSING",
            ConnState::LastAck => "LAST_ACK",
            ConnState::TimeWait => "TIME_WAIT",
            ConnState::DeleteTcb => "DELETE_TCB",
            ConnState::Unknown => "UNKNOWN",
        }
    }

    /// One-line human explanation, shown in the detailed cards.
    pub fn explain(self) -> &'static str {
        match self {
            ConnState::Closed => "socket is closed",
            ConnState::Listen => "waiting for incoming connections",
            ConnState::SynSent => "connection attempt sent, waiting for the peer to answer",
            ConnState::SynReceived => "peer's connection request received, handshake in progress",
            ConnState::Established => "connection is open and data can flow",
            ConnState::FinWait1 => "local side closed, waiting for the peer to acknowledge",
            ConnState::FinWait2 => "local close acknowledged, waiting for the peer to close",
            ConnState::CloseWait => "peer closed the connection but this process has not yet",
            ConnState::Closing => "both sides are closing at the same time",
            ConnState::LastAck => "waiting for the final acknowledgement before closing",
            ConnState::TimeWait => "closed cleanly, kernel keeps it briefly to absorb late packets",
            ConnState::DeleteTcb => "connection control block is being deleted",
            ConnState::Unknown => "state not reported by the operating system",
        }
    }
}

impl Serialize for ConnState {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl From<netstat2::TcpState> for ConnState {
    fn from(s: netstat2::TcpState) -> Self {
        use netstat2::TcpState as T;
        match s {
            T::Closed => ConnState::Closed,
            T::Listen => ConnState::Listen,
            T::SynSent => ConnState::SynSent,
            T::SynReceived => ConnState::SynReceived,
            T::Established => ConnState::Established,
            T::FinWait1 => ConnState::FinWait1,
            T::FinWait2 => ConnState::FinWait2,
            T::CloseWait => ConnState::CloseWait,
            T::Closing => ConnState::Closing,
            T::LastAck => ConnState::LastAck,
            T::TimeWait => ConnState::TimeWait,
            T::DeleteTcb => ConnState::DeleteTcb,
            _ => ConnState::Unknown,
        }
    }
}

/// How far an address can be reached from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Exposure {
    /// `127.0.0.0/8` or `::1` — only this machine.
    Loopback,
    /// `0.0.0.0` or `::` — every network interface.
    AllInterfaces,
    /// RFC 1918, CGNAT, link-local or IPv6 unique-local — the local network.
    Private,
    /// Routable on the public internet.
    Public,
    /// Multicast or broadcast.
    Multicast,
}

/// Classify an IP address by reachability scope.
pub fn classify(ip: IpAddr) -> Exposure {
    match ip {
        IpAddr::V4(v4) => classify_v4(v4),
        IpAddr::V6(v6) => {
            if v6.is_unspecified() {
                Exposure::AllInterfaces
            } else if v6.is_loopback() {
                Exposure::Loopback
            } else if let Some(mapped) = v6.to_ipv4_mapped() {
                classify_v4(mapped)
            } else if v6.is_multicast() {
                Exposure::Multicast
            } else if v6.is_unique_local() || v6.is_unicast_link_local() {
                Exposure::Private
            } else {
                Exposure::Public
            }
        }
    }
}

fn classify_v4(v4: Ipv4Addr) -> Exposure {
    let o = v4.octets();
    let cgnat = o[0] == 100 && (64..=127).contains(&o[1]);
    if v4.is_unspecified() {
        Exposure::AllInterfaces
    } else if v4.is_loopback() {
        Exposure::Loopback
    } else if v4.is_multicast() || v4.is_broadcast() {
        Exposure::Multicast
    } else if v4.is_private() || v4.is_link_local() || cgnat {
        Exposure::Private
    } else {
        Exposure::Public
    }
}

/// Port range class according to IANA conventions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PortClass {
    /// 0–1023, usually requires elevated rights to bind.
    WellKnown,
    /// 1024–49151, registered or user ports.
    Registered,
    /// 49152–65535, ephemeral / dynamic ports.
    Dynamic,
}

impl PortClass {
    /// Classify a port number.
    pub fn of(port: u16) -> Self {
        match port {
            0..=1023 => PortClass::WellKnown,
            1024..=49151 => PortClass::Registered,
            _ => PortClass::Dynamic,
        }
    }

    /// Human readable label.
    pub fn label(self) -> &'static str {
        match self {
            PortClass::WellKnown => "well-known / system range (0-1023)",
            PortClass::Registered => "registered / user range (1024-49151)",
            PortClass::Dynamic => "dynamic / ephemeral range (49152-65535)",
        }
    }
}

/// An `address:port` pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Endpoint {
    /// IP address.
    pub addr: IpAddr,
    /// Port number.
    pub port: u16,
}

impl Endpoint {
    /// Format as `addr:port`, bracketing IPv6 (`[::1]:80`).
    pub fn display(&self) -> String {
        match self.addr {
            IpAddr::V4(a) => format!("{a}:{}", self.port),
            IpAddr::V6(a) => format!("[{a}]:{}", self.port),
        }
    }
}

/// One entry of a process' parent chain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ancestor {
    /// Parent process id.
    pub pid: u32,
    /// Parent process name.
    pub name: String,
}

/// Everything we could learn about one process.
#[derive(Debug, Clone, Serialize)]
pub struct ProcessInfo {
    /// Process id.
    pub pid: u32,
    /// Executable name, e.g. `python.exe`.
    pub name: String,
    /// `false` when the process vanished or is invisible to us.
    pub resolved: bool,
    /// Full path of the executable, when readable.
    pub exe: Option<String>,
    /// Full command line.
    pub cmd: Vec<String>,
    /// Working directory, when readable.
    pub cwd: Option<String>,
    /// Owning user name (or raw uid / SID if the name is unknown).
    pub user: Option<String>,
    /// Parent chain, nearest parent first.
    pub ancestors: Vec<Ancestor>,
    /// Start time as unix seconds.
    pub start_time: Option<i64>,
    /// Seconds since the process started.
    pub run_time_secs: u64,
    /// Resident memory in bytes.
    pub memory_bytes: u64,
    /// Virtual memory in bytes.
    pub virtual_memory_bytes: u64,
    /// Accumulated CPU time in milliseconds.
    pub cpu_time_ms: u64,
    /// Scheduler status text (`Run`, `Sleep`, ...).
    pub status: String,
    /// TCP sockets owned by this process.
    pub tcp_sockets: usize,
    /// UDP sockets owned by this process.
    pub udp_sockets: usize,
}

impl ProcessInfo {
    /// Placeholder for a PID whose details cannot be read.
    pub fn unresolved(pid: u32) -> Self {
        ProcessInfo {
            pid,
            name: "<unknown>".to_string(),
            resolved: false,
            exe: None,
            cmd: Vec::new(),
            cwd: None,
            user: None,
            ancestors: Vec::new(),
            start_time: None,
            run_time_secs: 0,
            memory_bytes: 0,
            virtual_memory_bytes: 0,
            cpu_time_ms: 0,
            status: "unknown".to_string(),
            tcp_sockets: 0,
            udp_sockets: 0,
        }
    }
}

/// One socket plus all derived knowledge about it.
#[derive(Debug, Clone, Serialize)]
pub struct SocketRecord {
    /// TCP or UDP.
    pub protocol: Protocol,
    /// IP version of the local address.
    pub ip_version: IpVersion,
    /// Local endpoint.
    pub local: Endpoint,
    /// Remote endpoint (TCP only).
    pub remote: Option<Endpoint>,
    /// TCP state (TCP only).
    pub state: Option<ConnState>,
    /// Reachability of the local address.
    pub local_exposure: Exposure,
    /// Reachability of the remote address.
    pub remote_exposure: Option<Exposure>,
    /// IANA range of the local port.
    pub port_class: PortClass,
    /// Well-known service name for the local port, if any.
    pub service: Option<String>,
    /// Short description of that service.
    pub service_description: Option<String>,
    /// Owning PIDs reported by the OS (usually exactly one).
    pub pids: Vec<u32>,
    /// Resolved details for each owning PID.
    pub processes: Vec<ProcessInfo>,
    /// Linux only: socket inode.
    pub inode: Option<u32>,
    /// Linux only: uid owning the socket.
    pub socket_uid: Option<u32>,
}

impl SocketRecord {
    /// `true` for TCP LISTEN sockets and for every bound UDP socket.
    pub fn is_listening(&self) -> bool {
        match self.protocol {
            Protocol::Tcp => self.state == Some(ConnState::Listen),
            Protocol::Udp => true,
        }
    }
}

/// Aggregate numbers shown in the footer.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Summary {
    /// Number of sockets displayed.
    pub total: usize,
    /// TCP sockets displayed.
    pub tcp: usize,
    /// UDP sockets displayed.
    pub udp: usize,
    /// IPv4 sockets displayed.
    pub ipv4: usize,
    /// IPv6 sockets displayed.
    pub ipv6: usize,
    /// Listening sockets (TCP LISTEN + UDP).
    pub listening: usize,
    /// Established TCP connections.
    pub established: usize,
    /// TIME_WAIT / CLOSE_WAIT / FIN_WAIT etc.
    pub closing: usize,
    /// Distinct owning processes.
    pub unique_processes: usize,
    /// Listening sockets bound to every interface.
    pub exposed_listeners: usize,
    /// Connections whose peer is on the public internet.
    pub public_peers: usize,
    /// Sockets without a visible owning process.
    pub without_owner: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn classifies_ipv4() {
        assert_eq!(classify(ip("0.0.0.0")), Exposure::AllInterfaces);
        assert_eq!(classify(ip("127.0.0.1")), Exposure::Loopback);
        assert_eq!(classify(ip("192.168.1.10")), Exposure::Private);
        assert_eq!(classify(ip("10.0.0.5")), Exposure::Private);
        assert_eq!(classify(ip("172.16.0.1")), Exposure::Private);
        assert_eq!(classify(ip("100.64.0.1")), Exposure::Private);
        assert_eq!(classify(ip("169.254.1.1")), Exposure::Private);
        assert_eq!(classify(ip("224.0.0.251")), Exposure::Multicast);
        assert_eq!(classify(ip("8.8.8.8")), Exposure::Public);
        assert_eq!(classify(ip("100.128.0.1")), Exposure::Public);
    }

    #[test]
    fn classifies_ipv6() {
        assert_eq!(classify(ip("::")), Exposure::AllInterfaces);
        assert_eq!(classify(ip("::1")), Exposure::Loopback);
        assert_eq!(classify(ip("fe80::1")), Exposure::Private);
        assert_eq!(classify(ip("fd00::1")), Exposure::Private);
        assert_eq!(classify(ip("ff02::1")), Exposure::Multicast);
        assert_eq!(classify(ip("2001:4860:4860::8888")), Exposure::Public);
        assert_eq!(classify(ip("::ffff:127.0.0.1")), Exposure::Loopback);
    }

    #[test]
    fn port_classes() {
        assert_eq!(PortClass::of(80), PortClass::WellKnown);
        assert_eq!(PortClass::of(8080), PortClass::Registered);
        assert_eq!(PortClass::of(50000), PortClass::Dynamic);
    }

    #[test]
    fn endpoint_formatting() {
        let v4 = Endpoint { addr: ip("127.0.0.1"), port: 80 };
        let v6 = Endpoint { addr: ip("::1"), port: 443 };
        assert_eq!(v4.display(), "127.0.0.1:80");
        assert_eq!(v6.display(), "[::1]:443");
    }
}
