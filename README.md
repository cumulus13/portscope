<div align="center">

# 🔭 portscope

**See exactly which process owns which port, with every detail, in color.**

A cross-platform Rust replacement for `netstat -anob | findstr`, `lsof -i`, `ss -tulpn` and `fport`.
No PowerShell. No parsing of other tools' output. One static binary.

[![CI](https://github.com/cumulus13/portscope/actions/workflows/ci.yml/badge.svg)](https://github.com/cumulus13/portscope/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/portscope.svg)](https://crates.io/crates/portscope)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Platforms](https://img.shields.io/badge/platforms-Windows%20%7C%20Linux%20%7C%20macOS-success)

</div>


[![Demo](https://raw.githubusercontent.com/licface15/images/refs/heads/main/portscope/demo.gif)](https://raw.githubusercontent.com/licface15/images/refs/heads/main/portscope/demo.gif)

---

## ✨ Why

The old wrapper was this:

```bat
netstat -anob | grep -i :%1 -A 1
```

It prints a protocol, an address, a state, a PID and a process name. `portscope` answers the
questions you actually have next: *what is that process, where does it live, who started it,
how long has it run, is it exposed to the network, and how do I kill it?*

| Feature | Details |
|---|---|
| 🔌 Sockets | TCP and UDP, IPv4 and IPv6, all states |
| 🧬 Process details | PID, name, executable path, full command line, working directory, user, parent chain, start time, uptime, RSS/virtual memory, CPU time, status, socket counts |
| 🌍 Exposure analysis | loopback / all interfaces / LAN / public / multicast, for both local and remote side |
| 🔖 Service hints | ~100 well-known and developer ports (Postgres, Redis, Vite, Ollama, ...) |
| 🔎 Flexible queries | port, port range, `pid:`, process name, `cmd:`, `user:`, IP address |
| 🎨 Output | detailed cards, compact table (`--wide`), JSON, CSV; 256 colors and emoji |
| ⚡ Live mode | `--watch 2` refreshes in place |
| ☠️ Kill | `--kill` with confirmation and protected PIDs |
| 🖥️ Platforms | Windows, Linux, macOS on x86_64 and arm64 |

## 📦 Install

```bash
cargo install portscope          # installs `portscope` and the short alias `fport`
```

Or download a prebuilt archive from the [Releases](https://github.com/cumulus13/portscope/releases)
page (Windows `.zip`, Linux/macOS `.tar.gz`, SHA-256 checksums included).

Requires Rust 1.95 or newer when building from source. On macOS the Xcode Command Line Tools
must be installed (`xcode-select --install`) because a dependency generates bindings with bindgen.

### Migrating from `fport.bat`

`cargo install portscope` also installs `fport`, so existing habits keep working:

```text
fport 23054
```

Delete or rename `c:\TOOLS\pyx\fport.bat` (or put the cargo bin directory earlier in `PATH`),
otherwise the batch file shadows the new binary.

## 🚀 Quick start

```bash
portscope 23054                  # who owns port 23054? (detailed card)
portscope                        # everything, as a table
portscope 3000-3100 -l           # listening sockets in a range
portscope nginx --wide           # every socket of nginx with user, memory, path
portscope -e -t --sort name      # established TCP connections grouped by process
portscope 443 -R                 # also match connections going TO remote port 443
portscope 8080 -f json           # machine readable
portscope 8080 --kill            # kill the owner of 8080 (asks first)
portscope -l -w 2                # live view, every 2 seconds
```

### Detailed card (real output, colors omitted)

```text
🔭 portscope v0.1.0  12:05:47  vm  Linux (Ubuntu 24.04) · x86_64

┌─ 🟢 TCP 0.0.0.0:23054  LISTENING
│ 🌍 Exposure    ALL interfaces: reachable from every network this host is on
│ 🚦 State       LISTENING  waiting for incoming connections
│ 🔖 Service     no well-known service registered for this port
│ 🧭 Family      IPv4 · TCP · port is registered / user range (1024-49151)
│ 🐧 Kernel      socket inode 6790 · socket uid 0
├─ 🧬 3063 python3
│ 📦 Executable  /usr/bin/python3.12
│ 📜 Command     python3 -m http.server 23054
│ 📁 Work dir    /home/claude/portscope
│ 👤 User        root
│ 👪 Parents     sh (3047) ← process_api (1)
│ 🕒 Started     2026-12-01 12:05:45 +00:00  (2s ago)
│ 🧠 Memory      19.4 MiB resident · 26.0 MiB virtual
│ 🔥 CPU time    60 ms · status Sleeping
│ 🔗 Sockets     1 TCP + 0 UDP owned by this process
└────────────────────────────────────────────────────────────────────────────
```

### Compact table

```text
    PROTO  LOCAL ADDRESS   REMOTE ADDRESS  STATE      SCOPE     PID   PROCESS  SERVICE
🟢  TCP    0.0.0.0:2024    *:*             LISTENING  ALL-IF    -     -        -
🟣  UDP    0.0.0.0:5353    *:*             BOUND      ALL-IF    3077  python3  mdns
🟢  TCP    127.0.0.1:8000  *:*             LISTENING  LOOPBACK  3075  python3  http-alt
🟢  TCP    0.0.0.0:23054   *:*             LISTENING  ALL-IF    3073  python3  -
```

With a terminal that supports color, every field has its own color. See
[docs/OUTPUT.md](docs/OUTPUT.md) for the legend.

## 🧭 How it works

```mermaid
flowchart LR
    CLI[/"portscope 8080 -l"/] --> P[clap parser]
    P --> C[collect::snapshot]
    C -->|sockets| N["netstat2<br/>(OS APIs)"]
    C -->|processes, users| S["sysinfo<br/>(OS APIs)"]
    N --> R[(SocketRecord list)]
    S --> R
    R --> F[filter::Filter]
    F --> A[analysis: sort + summary]
    A --> V{format}
    V -->|cards| O1[render_cards]
    V -->|table| O2[render_table]
    V -->|json| O3[render_json]
    V -->|csv| O4[render_csv]
```

More diagrams (sequence, data model, TCP state machine, CI/CD) live in
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [docs/CI_CD.md](docs/CI_CD.md).

## 🔎 Query syntax

Several queries are OR-ed; flags such as `-t` or `-l` are AND-ed on top.

| Query | Meaning |
|---|---|
| `8080` or `:8080` | local port |
| `3000-3100` | local port range |
| `pid:1234` | owning process id |
| `nginx` or `name:nginx` | process name or executable path (substring, case-insensitive) |
| `cmd:http.server` | command line substring |
| `user:hadi` | owning user |
| `127.0.0.1`, `addr:::1` | local or remote IP |

Full reference: [docs/USAGE.md](docs/USAGE.md).

## 🔢 Exit codes

| Code | Meaning |
|---|---|
| `0` | at least one socket matched |
| `1` | nothing matched (handy in scripts: `portscope 8080 >/dev/null && echo busy`) |
| `2` | error or invalid usage |

## 🔐 Permissions

* **Windows**: PID and name of most processes are visible to a normal user; path, command line
  and user of processes owned by others or by the system need an elevated terminal.
* **Linux**: sockets of other users show no owner unless you run with `sudo`.
* **macOS**: same as Linux; some system processes stay hidden even with `sudo` (SIP).

Details per OS: [docs/PLATFORMS.md](docs/PLATFORMS.md).

## 🛠️ Development

```bash
cargo fmt --all
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

See [CONTRIBUTING.md](CONTRIBUTING.md). Releasing is documented in
[docs/PUBLISHING.md](docs/PUBLISHING.md).

## 📚 Documentation index

| File | Content |
|---|---|
| [docs/USAGE.md](docs/USAGE.md) | every flag, recipes, scripting with `jq` |
| [docs/OUTPUT.md](docs/OUTPUT.md) | color and emoji legend, JSON schema, CSV columns |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | modules, data model, sequence and state diagrams |
| [docs/PLATFORMS.md](docs/PLATFORMS.md) | how each OS is queried, permissions, limitations |
| [CHANGELOG.md](CHANGELOG.md) | release notes |
| [SECURITY.md](SECURITY.md) | reporting vulnerabilities |

## 📄 License

MIT © 2026 Hadi Cahyadi

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)