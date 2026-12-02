# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.4] - 2026-12-01

### Added
- Initial release.
- Native socket enumeration (TCP/UDP, IPv4/IPv6) on Windows, Linux and macOS without
  shelling out to `netstat`, `lsof`, `ss` or PowerShell.
- Deep process details per socket: PID, name, executable path, full command line,
  working directory, user, parent chain, start time, uptime, resident/virtual memory,
  accumulated CPU time, scheduler status and per-process socket counts.
- Exposure analysis (loopback / all interfaces / LAN / public / multicast), port range
  classification and a built-in table of ~100 well-known service ports.
- Query selectors: port, port range, `pid:`, process name, `cmd:`, `user:`, IP address.
- Filters: `--tcp`, `--udp`, `--ipv4`, `--ipv6`, `--listening`, `--established`,
  `--state`, `--remote-port`.
- Output formats: detailed cards, compact table (`--wide`), JSON and CSV.
- 256-color output with emoji (`--color`, `--no-emoji`, `NO_COLOR`, `CLICOLOR_FORCE`).
- `--watch` live mode and guarded `--kill` / `--yes`.
- `fport` alias binary as a drop-in replacement for `fport.bat`.
- GitHub Actions CI (fmt, clippy, tests on 5 runners, MSRV, docs, package) and a
  release workflow producing 8 binary archives plus crates.io publishing.

[Unreleased]: https://github.com/cumulus13/portscope/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/cumulus13/portscope/releases/tag/v0.1.0
