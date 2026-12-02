# Architecture

`portscope` is a library crate with two thin binaries (`portscope`, `fport`). All behaviour lives in
the library so it can be tested without spawning processes.

## Module map

```mermaid
flowchart TD
    main["main.rs / bin/fport.rs"] --> app
    app["app.rs<br/>program flow"] --> cli["cli.rs<br/>clap definition"]
    app --> collect["collect.rs<br/>sockets + processes"]
    app --> filter["filter.rs<br/>selectors + flags"]
    app --> analysis["analysis.rs<br/>sort + summary"]
    app --> render["render.rs<br/>cards, table, json, csv"]
    cli --> filter
    collect --> model["model.rs<br/>data types"]
    collect --> services["services.rs<br/>port table"]
    filter --> model
    analysis --> model
    render --> model
    render --> style["style.rs<br/>ANSI + emoji"]
    render --> units["units.rs<br/>formatting"]
    collect --> units
    app --> error["error.rs"]
    collect --> error
```

| Module | Responsibility |
|---|---|
| `cli` | clap derive structs, value enums, `Cli::filter()` |
| `filter` | `Selector` parsing (`parse_selector`) and `Filter::matches` |
| `collect` | `snapshot()` merges `netstat2` sockets with `sysinfo` processes; `kill_pids()` |
| `model` | `SocketRecord`, `ProcessInfo`, `ConnState`, `Exposure`, `PortClass`, `Summary` |
| `analysis` | `sort_records`, `summarize` |
| `render` | pure functions turning records into `String`s |
| `style` | `Painter` (color on/off, emoji on/off) and the palette |
| `services` | sorted static table of well-known ports, binary search |
| `units` | bytes, durations, local time, truncation |
| `app` | orchestration, color detection, watch loop, kill flow, exit codes |

## Sequence of one run

```mermaid
sequenceDiagram
    autonumber
    actor U as User
    participant A as app::run
    participant CL as clap
    participant CO as collect::snapshot
    participant NS as netstat2
    participant SI as sysinfo
    participant F as Filter
    participant R as render

    U->>A: portscope 23054 --wide
    A->>CL: parse_from(args)
    CL-->>A: Cli (selectors, flags)
    A->>CO: snapshot()
    CO->>NS: get_sockets_info(IPv4+IPv6, TCP+UDP)
    NS-->>CO: sockets + owning PIDs
    CO->>SI: refresh_processes(All)
    SI-->>CO: process table
    CO->>CO: build ProcessInfo per PID (cached), parent chain, counts
    CO-->>A: Snapshot
    A->>F: matches(record) for every record
    F-->>A: shown records
    A->>A: sort_records, limit
    A->>R: render_banner + cards/table + summary
    R-->>A: String
    A-->>U: stdout (exit 0 or 1)
```

## Data model

```mermaid
classDiagram
    class Snapshot {
        +Vec~SocketRecord~ records
        +String host
        +String os
        +String arch
        +Option~bool~ elevated
        +i64 generated_at
        +Duration elapsed
    }
    class SocketRecord {
        +Protocol protocol
        +IpVersion ip_version
        +Endpoint local
        +Option~Endpoint~ remote
        +Option~ConnState~ state
        +Exposure local_exposure
        +Option~Exposure~ remote_exposure
        +PortClass port_class
        +Option~String~ service
        +Vec~u32~ pids
        +Vec~ProcessInfo~ processes
        +Option~u32~ inode
        +Option~u32~ socket_uid
    }
    class ProcessInfo {
        +u32 pid
        +String name
        +bool resolved
        +Option~String~ exe
        +Vec~String~ cmd
        +Option~String~ cwd
        +Option~String~ user
        +Vec~Ancestor~ ancestors
        +Option~i64~ start_time
        +u64 run_time_secs
        +u64 memory_bytes
        +u64 virtual_memory_bytes
        +u64 cpu_time_ms
        +String status
        +usize tcp_sockets
        +usize udp_sockets
    }
    class Endpoint { +IpAddr addr +u16 port }
    class Ancestor { +u32 pid +String name }
    class Summary { +usize total +usize listening +usize exposed_listeners }
    Snapshot "1" --> "*" SocketRecord
    SocketRecord "1" --> "*" ProcessInfo
    SocketRecord --> Endpoint
    ProcessInfo --> "*" Ancestor
```

## TCP states understood

```mermaid
stateDiagram-v2
    [*] --> CLOSED
    CLOSED --> LISTENING: passive open
    LISTENING --> SYN_RECEIVED: SYN received
    CLOSED --> SYN_SENT: active open
    SYN_SENT --> ESTABLISHED: SYN+ACK
    SYN_RECEIVED --> ESTABLISHED: ACK
    ESTABLISHED --> FIN_WAIT_1: local close
    ESTABLISHED --> CLOSE_WAIT: peer close
    FIN_WAIT_1 --> FIN_WAIT_2: ACK of FIN
    FIN_WAIT_1 --> CLOSING: simultaneous close
    FIN_WAIT_2 --> TIME_WAIT: peer FIN
    CLOSING --> TIME_WAIT: ACK
    CLOSE_WAIT --> LAST_ACK: local close
    LAST_ACK --> CLOSED: ACK
    TIME_WAIT --> CLOSED: 2*MSL timeout
```

A pile of `CLOSE_WAIT` sockets owned by one process usually means that process forgets to close
connections. `TIME_WAIT` sockets normally have no owner (kernel-held), which is why they appear
as "without visible owner".

## Filter semantics

```mermaid
flowchart TD
    R[record] --> P{--tcp / --udp set?}
    P -->|no match| X[drop]
    P -->|ok| I{--ipv4 / --ipv6 set?}
    I -->|no match| X
    I -->|ok| S{-l / -e / -s set?}
    S -->|none match| X
    S -->|ok| Q{any query?}
    Q -->|no queries| K[keep]
    Q -->|any selector matches| K
    Q -->|none matches| X
```

* Protocol flags, IP flags and the state group are AND-ed.
* Inside the state group (`-l`, `-e`, `-s`) any match is enough.
* Queries are OR-ed.
* Port queries match the local port; `-R` also matches the remote port.

## Design decisions

1. **No external commands.** Sockets come from OS APIs through `netstat2`
   (iphlpapi on Windows, netlink `sock_diag` on Linux, libproc on macOS); processes come from `sysinfo`.
2. **Pure rendering.** `render` returns `String`s and never touches the terminal, so output is unit-testable.
3. **Own ANSI layer.** 256-color escapes are tiny and portable; Windows consoles get VT mode through
   `enable-ansi-support`. `NO_COLOR`, `CLICOLOR_FORCE`, `TERM=dumb` and `--color` are honoured.
4. **Wide-character aware tables.** Column widths use `unicode-width`, so emoji do not break alignment.
5. **`#![forbid(unsafe_code)]`** through `[lints.rust]`; every platform detail is inside dependencies.
6. **Exit codes** follow `grep` conventions so the tool is scriptable.
7. **Safety rails for `--kill`.** It needs a query or filter, asks for confirmation unless `--yes`,
   and never touches PID 0, 1, 4 or portscope itself.


## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)