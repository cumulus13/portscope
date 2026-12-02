# Platform notes

`portscope` contains no `cfg(target_os)` logic of its own except Linux-only socket metadata and a
Windows-only console setup. Platform differences come from its two data sources.

```mermaid
flowchart LR
    subgraph Windows
      W1["iphlpapi<br/>GetExtendedTcpTable / UdpTable"] --> N
      W2["Toolhelp / NtQuery APIs"] --> S
    end
    subgraph Linux
      L1["netlink sock_diag"] --> N
      L2["/proc/&lt;pid&gt;/fd, stat, cmdline, status"] --> S
    end
    subgraph macOS
      M1["libproc proc_pidfdinfo"] --> N
      M2["libproc + sysctl"] --> S
    end
    N["netstat2"] --> P[portscope]
    S["sysinfo"] --> P
```

| | Windows | Linux | macOS |
|---|---|---|---|
| Sockets | all TCP/UDP with owner PID | all sockets; owner PID only for processes you can inspect | sockets of processes you can inspect |
| Process path / cmdline / cwd | readable for your processes; elevated terminal for others | readable for your processes; `sudo` for others | readable for your processes; `sudo` for others, SIP hides some |
| Kernel info (inode, socket uid) | n/a | shown | n/a |
| `TIME_WAIT` owner | PID 0 (shown as no owner) | none | none |
| Elevation detection | unknown (`elevated: null`) | root check | root check |
| Colors | VT mode enabled automatically | native | native |

## Windows

* Use Windows Terminal or any VT-capable console. Legacy conhost is supported through VT enabling.
* No PowerShell, `netstat.exe` or WMI is spawned. Everything is in-process.
* PID 4 is `System`; it owns kernel listeners such as SMB (445) and HTTP.sys. `--kill` refuses it.

## Linux

* Without `sudo`, sockets owned by other users appear with *no visible owner*. The footer says so.
* Containers: you only see the network namespace of the container.

## macOS

* The dependency `netstat2` generates libproc bindings with bindgen at build time. Install the
  Command Line Tools (`xcode-select --install`) before `cargo install`.
* Prebuilt release archives avoid that requirement.

## Known limitations

* Service names are hints from a static table, not from the OS service database.
* Windows service names (for `svchost.exe` hosts) are not resolved yet.
* No reverse DNS lookups; addresses are shown numerically on purpose (fast, no network traffic).
* Raw sockets, Unix domain sockets and ICMP are out of scope.
* Intel macOS builds use GitHub's `macos-15-intel` runner, which GitHub retires in fall 2027.

## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)