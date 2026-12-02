//! Gathers sockets (via `netstat2`) and enriches them with process details
//! (via `sysinfo`). No external commands, no PowerShell, no `netstat` parsing.

use crate::error::{Error, Result};
use crate::model::{
    classify, Ancestor, ConnState, Endpoint, IpVersion, PortClass, ProcessInfo, Protocol, SocketRecord,
};
use crate::services;
use crate::units::now_unix;
use netstat2::{get_sockets_info, AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo};
use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, Users};

/// Maximum number of parents shown per process.
const MAX_ANCESTORS: usize = 8;

/// One complete observation of the machine.
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// Every socket the OS reported, enriched.
    pub records: Vec<SocketRecord>,
    /// Host name.
    pub host: String,
    /// OS name and version.
    pub os: String,
    /// CPU architecture (`x86_64`, `aarch64`, ...).
    pub arch: String,
    /// `Some(true)` when running as root; `None` when unknown (Windows).
    pub elevated: Option<bool>,
    /// Unix time of the observation.
    pub generated_at: i64,
    /// Wall-clock time spent collecting.
    pub elapsed: Duration,
}

/// Take a snapshot of all TCP/UDP sockets over IPv4 and IPv6.
pub fn snapshot() -> Result<Snapshot> {
    let started = Instant::now();

    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP | ProtocolFlags::UDP,
    )
    .map_err(|e| Error::Sockets(e.to_string()))?;

    let mut sys = System::new().map_err(|e| Error::System(e.to_string()))?;
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, ProcessRefreshKind::everything());
    let users = Users::new_with_refreshed_list().ok();

    // How many TCP / UDP sockets does each PID own?
    let mut counts: HashMap<u32, (usize, usize)> = HashMap::new();
    for si in &sockets {
        let is_tcp = matches!(si.protocol_socket_info, ProtocolSocketInfo::Tcp(_));
        for pid in &si.associated_pids {
            let entry = counts.entry(*pid).or_default();
            if is_tcp {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
    }

    let mut cache: HashMap<u32, ProcessInfo> = HashMap::new();
    let mut records = Vec::with_capacity(sockets.len());

    for si in sockets {
        let (protocol, local, remote, state) = match &si.protocol_socket_info {
            ProtocolSocketInfo::Tcp(t) => (
                Protocol::Tcp,
                Endpoint { addr: t.local_addr, port: t.local_port },
                Some(Endpoint { addr: t.remote_addr, port: t.remote_port }),
                Some(ConnState::from(t.state)),
            ),
            ProtocolSocketInfo::Udp(u) => {
                (Protocol::Udp, Endpoint { addr: u.local_addr, port: u.local_port }, None, None)
            }
        };

        let mut pids = si.associated_pids.clone();
        pids.sort_unstable();
        pids.dedup();

        let processes: Vec<ProcessInfo> = pids
            .iter()
            .filter(|pid| **pid != 0)
            .map(|pid| {
                cache
                    .entry(*pid)
                    .or_insert_with(|| build_process(*pid, &sys, users.as_ref(), &counts))
                    .clone()
            })
            .collect();

        let service = services::lookup(local.port);

        #[cfg(any(target_os = "linux", target_os = "android"))]
        let (inode, socket_uid) = (Some(si.inode), Some(si.uid));
        #[cfg(not(any(target_os = "linux", target_os = "android")))]
        let (inode, socket_uid) = (None, None);

        records.push(SocketRecord {
            protocol,
            ip_version: IpVersion::of(local.addr),
            local,
            remote,
            state,
            local_exposure: classify(local.addr),
            remote_exposure: remote.map(|r| classify(r.addr)),
            port_class: PortClass::of(local.port),
            service: service.map(|s| s.name.to_string()),
            service_description: service.map(|s| s.description.to_string()),
            pids,
            processes,
            inode,
            socket_uid,
        });
    }

    Ok(Snapshot {
        records,
        host: System::host_name().unwrap_or_else(|_| "unknown-host".to_string()),
        os: System::long_os_version()
            .or_else(|_| System::name())
            .unwrap_or_else(|_| std::env::consts::OS.to_string()),
        arch: System::cpu_arch(),
        elevated: is_elevated(&sys),
        generated_at: now_unix(),
        elapsed: started.elapsed(),
    })
}

fn build_process(
    pid: u32,
    sys: &System,
    users: Option<&Users>,
    counts: &HashMap<u32, (usize, usize)>,
) -> ProcessInfo {
    let Some(p) = sys.process(Pid::from_u32(pid)) else {
        let mut info = ProcessInfo::unresolved(pid);
        let (t, u) = counts.get(&pid).copied().unwrap_or_default();
        info.tcp_sockets = t;
        info.udp_sockets = u;
        return info;
    };

    let (tcp_sockets, udp_sockets) = counts.get(&pid).copied().unwrap_or_default();

    let user = p.user_id().map(|uid| {
        users
            .and_then(|u| u.get_user_by_id(uid))
            .map(|u| u.name().to_string())
            .unwrap_or_else(|| uid.to_string())
    });

    let start = p.start_time();

    ProcessInfo {
        pid,
        name: p.name().to_string_lossy().into_owned(),
        resolved: true,
        exe: p.exe().map(|e| e.display().to_string()),
        cmd: p.cmd().iter().map(|c| c.to_string_lossy().into_owned()).collect(),
        cwd: p.cwd().map(|c| c.display().to_string()),
        user,
        ancestors: ancestors_of(pid, sys),
        start_time: if start > 0 { Some(start as i64) } else { None },
        run_time_secs: p.run_time(),
        memory_bytes: p.memory(),
        virtual_memory_bytes: p.virtual_memory(),
        cpu_time_ms: p.accumulated_cpu_time(),
        status: p.status().to_string(),
        tcp_sockets,
        udp_sockets,
    }
}

fn ancestors_of(pid: u32, sys: &System) -> Vec<Ancestor> {
    let mut out = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    seen.insert(pid);
    let mut current = sys.process(Pid::from_u32(pid)).and_then(|p| p.parent());
    while let Some(parent) = current {
        let id = parent.as_u32();
        if id == 0 || !seen.insert(id) || out.len() >= MAX_ANCESTORS {
            break;
        }
        match sys.process(parent) {
            Some(pp) => {
                out.push(Ancestor { pid: id, name: pp.name().to_string_lossy().into_owned() });
                current = pp.parent();
            }
            None => {
                out.push(Ancestor { pid: id, name: "<exited>".to_string() });
                break;
            }
        }
    }
    out
}

#[cfg(unix)]
fn is_elevated(sys: &System) -> Option<bool> {
    let me = sysinfo::get_current_pid().ok()?;
    let uid = sys.process(me)?.effective_user_id()?;
    Some(uid.to_string() == "0")
}

#[cfg(not(unix))]
fn is_elevated(_sys: &System) -> Option<bool> {
    None
}

/// Kill the given PIDs. Returns `(pid, success)` pairs.
pub fn kill_pids(pids: &[u32]) -> Result<Vec<(u32, bool)>> {
    let mut sys = System::new().map_err(|e| Error::System(e.to_string()))?;
    let targets: Vec<Pid> = pids.iter().map(|p| Pid::from_u32(*p)).collect();
    sys.refresh_processes(ProcessesToUpdate::Some(&targets), true);
    Ok(pids
        .iter()
        .map(|pid| {
            let ok = sys.process(Pid::from_u32(*pid)).map(|p| p.kill()).unwrap_or(false);
            (*pid, ok)
        })
        .collect())
}
