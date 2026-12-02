//! Sorting and summarising of socket records.

use crate::model::{ConnState, Exposure, Protocol, SocketRecord, Summary};
use std::cmp::Ordering;
use std::collections::HashSet;

/// Column used to order the output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    /// Local port (default).
    Port,
    /// Owning process id.
    Pid,
    /// Protocol, then port.
    Proto,
    /// TCP state, then port.
    State,
    /// Process name.
    Name,
    /// Resident memory of the owner.
    Memory,
}

fn state_rank(s: Option<ConnState>) -> u8 {
    match s {
        Some(ConnState::Listen) => 0,
        Some(ConnState::Established) => 1,
        Some(ConnState::SynSent | ConnState::SynReceived) => 2,
        Some(ConnState::CloseWait) => 3,
        Some(ConnState::FinWait1 | ConnState::FinWait2 | ConnState::Closing | ConnState::LastAck) => 4,
        Some(ConnState::TimeWait) => 5,
        Some(_) => 6,
        None => 7,
    }
}

fn first_name(r: &SocketRecord) -> String {
    r.processes.first().map(|p| p.name.to_lowercase()).unwrap_or_default()
}

fn memory(r: &SocketRecord) -> u64 {
    r.processes.iter().map(|p| p.memory_bytes).max().unwrap_or(0)
}

fn by_port(a: &SocketRecord, b: &SocketRecord) -> Ordering {
    (a.local.port, a.protocol, a.local.addr, a.remote.map(|e| (e.addr, e.port))).cmp(&(
        b.local.port,
        b.protocol,
        b.local.addr,
        b.remote.map(|e| (e.addr, e.port)),
    ))
}

/// Sort in place.
pub fn sort_records(records: &mut [SocketRecord], key: SortKey, reverse: bool) {
    records.sort_by(|a, b| {
        let primary = match key {
            SortKey::Port => Ordering::Equal,
            SortKey::Pid => a.pids.first().cmp(&b.pids.first()),
            SortKey::Proto => a.protocol.cmp(&b.protocol),
            SortKey::State => state_rank(a.state).cmp(&state_rank(b.state)),
            SortKey::Name => first_name(a).cmp(&first_name(b)),
            SortKey::Memory => memory(a).cmp(&memory(b)),
        };
        primary.then_with(|| by_port(a, b))
    });
    if reverse {
        records.reverse();
    }
}

/// Aggregate the records that are about to be shown.
pub fn summarize(records: &[SocketRecord]) -> Summary {
    let mut s = Summary { total: records.len(), ..Default::default() };
    let mut pids: HashSet<u32> = HashSet::new();
    for r in records {
        match r.protocol {
            Protocol::Tcp => s.tcp += 1,
            Protocol::Udp => s.udp += 1,
        }
        if r.ip_version == crate::model::IpVersion::V4 {
            s.ipv4 += 1;
        } else {
            s.ipv6 += 1;
        }
        if r.is_listening() {
            s.listening += 1;
            if r.local_exposure == Exposure::AllInterfaces {
                s.exposed_listeners += 1;
            }
        }
        match r.state {
            Some(ConnState::Established) => s.established += 1,
            Some(
                ConnState::TimeWait
                | ConnState::CloseWait
                | ConnState::FinWait1
                | ConnState::FinWait2
                | ConnState::Closing
                | ConnState::LastAck,
            ) => s.closing += 1,
            _ => {}
        }
        if r.remote_exposure == Some(Exposure::Public) && r.state != Some(ConnState::Listen) {
            s.public_peers += 1;
        }
        if r.processes.is_empty() {
            s.without_owner += 1;
        }
        pids.extend(r.pids.iter().copied().filter(|p| *p != 0));
    }
    s.unique_processes = pids.len();
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{classify, Endpoint, IpVersion, PortClass};

    fn r(port: u16, proto: Protocol, state: Option<ConnState>, pid: u32) -> SocketRecord {
        let a = "0.0.0.0".parse().unwrap();
        SocketRecord {
            protocol: proto,
            ip_version: IpVersion::V4,
            local: Endpoint { addr: a, port },
            remote: None,
            state,
            local_exposure: classify(a),
            remote_exposure: None,
            port_class: PortClass::of(port),
            service: None,
            service_description: None,
            pids: vec![pid],
            processes: vec![],
            inode: None,
            socket_uid: None,
        }
    }

    #[test]
    fn sorts_by_port_pid_and_reverse() {
        let mut v = vec![
            r(300, Protocol::Tcp, Some(ConnState::Listen), 9),
            r(100, Protocol::Udp, None, 5),
            r(200, Protocol::Tcp, Some(ConnState::Established), 7),
        ];
        sort_records(&mut v, SortKey::Port, false);
        assert_eq!(v.iter().map(|x| x.local.port).collect::<Vec<_>>(), vec![100, 200, 300]);
        sort_records(&mut v, SortKey::Pid, false);
        assert_eq!(v.iter().map(|x| x.pids[0]).collect::<Vec<_>>(), vec![5, 7, 9]);
        sort_records(&mut v, SortKey::Port, true);
        assert_eq!(v[0].local.port, 300);
        sort_records(&mut v, SortKey::State, false);
        assert_eq!(v[0].state, Some(ConnState::Listen));
    }

    #[test]
    fn summary_counts() {
        let v = vec![
            r(80, Protocol::Tcp, Some(ConnState::Listen), 1),
            r(81, Protocol::Tcp, Some(ConnState::Established), 1),
            r(53, Protocol::Udp, None, 2),
            r(82, Protocol::Tcp, Some(ConnState::TimeWait), 0),
        ];
        let s = summarize(&v);
        assert_eq!((s.total, s.tcp, s.udp), (4, 3, 1));
        assert_eq!(s.listening, 2);
        assert_eq!(s.established, 1);
        assert_eq!(s.closing, 1);
        assert_eq!(s.unique_processes, 2);
        assert_eq!(s.exposed_listeners, 2);
        assert_eq!(s.without_owner, 4);
    }
}
