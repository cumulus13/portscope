# Output reference

## Table columns

| Column | Meaning |
|---|---|
| (dot) | state indicator |
| PROTO | `TCP` or `UDP` |
| LOCAL ADDRESS | local `addr:port` (IPv6 in brackets) |
| REMOTE ADDRESS | peer for connections, `*:*` for listeners |
| STATE | TCP state, or `BOUND` for UDP |
| SCOPE | reachability of the local address (listeners) or the peer (connections) |
| PID | first owning PID, `+N` when the OS reports several, `-` when none is visible |
| PROCESS | process name |
| SERVICE | well-known service hint for the local port |
| USER, MEMORY, UPTIME, EXECUTABLE | only with `--wide`; taken from the first owning process |

## Scope values

| Scope | Addresses | Color | Meaning |
|---|---|---|---|
| `LOOPBACK` | `127.0.0.0/8`, `::1` | green | only this machine |
| `ALL-IF` | `0.0.0.0`, `::` | orange | every network interface |
| `LAN` | RFC 1918, `100.64.0.0/10`, `169.254.0.0/16`, `fc00::/7`, `fe80::/10` | blue | local network |
| `PUBLIC` | everything routable | red | the internet |
| `MCAST` | multicast, broadcast | gray | group traffic |

## State dots

| Dot | State |
|---|---|
| 🟢 | LISTENING |
| 🔵 | ESTABLISHED |
| 🟡 | SYN_SENT, SYN_RECEIVED |
| 🟠 | CLOSE_WAIT |
| 🟣 | FIN_WAIT_*, CLOSING, LAST_ACK, and UDP |
| ⚪ | TIME_WAIT |
| 🔴 | CLOSED, DELETE_TCB, unknown |

## Color legend (256-color palette)

| Item | Color |
|---|---|
| TCP / UDP tag | cyan-blue / magenta |
| port number | bold yellow |
| address | white |
| PID | bold pink |
| process name | bold light green |
| path | light blue |
| command line | sand |
| user | lavender |
| memory | salmon |
| times | teal |
| service | gold |
| good / warning / danger | green / orange / red |
| labels, hints | gray |

## Card icons

🌍 exposure, 📡 peer, 🚦 state, 🔖 service, 🧭 family, 🐧 kernel info (Linux), 🧬 process,
📦 executable, 📜 command line, 📁 working directory, 👤 user, 👪 parents, 🕒 start time,
🧠 memory, 🔥 CPU time, 🔗 socket counts, 🙈 unavailable.

`--no-emoji` replaces them with ASCII markers.

## JSON schema (`--format json`)

```jsonc
{
  "tool": "portscope",
  "version": "0.1.0",
  "generated_at": 1796126630,          // unix seconds
  "host": "vm",
  "os": "Linux (Ubuntu 24.04)",
  "arch": "x86_64",
  "elevated": true,                      // null when unknown (Windows)
  "elapsed_ms": 4,
  "summary": { "total": 1, "tcp": 1, "udp": 0, "ipv4": 1, "ipv6": 0, "listening": 1,
               "established": 0, "closing": 0, "unique_processes": 1,
               "exposed_listeners": 1, "public_peers": 0, "without_owner": 0 },
  "sockets": [{
    "protocol": "tcp",                   // "tcp" | "udp"
    "ip_version": "ipv4",
    "local":  { "addr": "0.0.0.0", "port": 23054 },
    "remote": { "addr": "0.0.0.0", "port": 0 },   // null for UDP
    "state": "LISTENING",                // null for UDP
    "local_exposure": "all_interfaces",  // loopback | all_interfaces | private | public | multicast
    "remote_exposure": null,
    "port_class": "registered",          // well_known | registered | dynamic
    "service": null,
    "service_description": null,
    "pids": [3063],
    "processes": [{
      "pid": 3063, "name": "python3", "resolved": true,
      "exe": "/usr/bin/python3.12",
      "cmd": ["python3", "-m", "http.server", "23054"],
      "cwd": "/home/claude/portscope", "user": "root",
      "ancestors": [{ "pid": 3047, "name": "sh" }],
      "start_time": 1796126745, "run_time_secs": 2,
      "memory_bytes": 20348928, "virtual_memory_bytes": 27262976,
      "cpu_time_ms": 60, "status": "Sleeping",
      "tcp_sockets": 1, "udp_sockets": 0
    }],
    "inode": 6790, "socket_uid": 0       // Linux only, otherwise null
  }]
}
```

## CSV columns

`protocol, ip_version, local_address, local_port, remote_address, remote_port, state, scope, service,
pid, process, user, exe, cmdline, memory_bytes, start_time` (one row per socket, first owner).
Fields containing commas, quotes or newlines are quoted per RFC 4180.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)