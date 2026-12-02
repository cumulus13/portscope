# Usage reference

```text
portscope [OPTIONS] [QUERY]...
```

`fport` is an identical alias.

## Queries

| Query | Meaning | Example |
|---|---|---|
| `N` / `:N` | local port | `portscope 8080` |
| `A-B` | local port range (inclusive) | `portscope 3000-3100` |
| `pid:N` | owning process id | `portscope pid:4242` |
| `TEXT` / `name:TEXT` | process name or executable path contains TEXT | `portscope nginx` |
| `cmd:TEXT` | command line contains TEXT | `portscope cmd:http.server` |
| `user:NAME` | owner contains NAME | `portscope user:postgres` |
| `IP` / `addr:IP` | local or remote address equals IP | `portscope 10.0.0.5` |

Queries are case-insensitive and OR-ed: `portscope 80 443 nginx`.

## Filters

| Flag | Meaning |
|---|---|
| `-t`, `--tcp` | TCP only |
| `-u`, `--udp` | UDP only |
| `-4`, `--ipv4` | IPv4 only |
| `-6`, `--ipv6` | IPv6 only |
| `-l`, `--listening` | listening TCP sockets and bound UDP sockets |
| `-e`, `--established` | established TCP connections |
| `-s`, `--state LIST` | explicit states: `listen, established, time-wait, close-wait, syn-sent, syn-recv, fin-wait1, fin-wait2, closing, last-ack, closed` (comma separated or repeated) |
| `-R`, `--remote-port` | port queries also match the remote port |

If neither `-t` nor `-u` is given, both are shown (same for `-4`/`-6`).

## Output

| Flag | Meaning |
|---|---|
| `-f`, `--format auto\|cards\|table\|json\|csv` | `auto` = cards for 1 to 8 results, table otherwise |
| `--wide` | table gets USER, MEMORY, UPTIME, EXECUTABLE columns |
| `--sort port\|pid\|proto\|state\|name\|memory` | sort column (ties broken by port) |
| `--reverse` | reverse the order |
| `--limit N` | show at most N sockets |
| `--no-summary` | hide the footer |
| `--color auto\|always\|never` | color policy |
| `--no-emoji` | ASCII markers instead of emoji |

Environment: `NO_COLOR` disables color, `CLICOLOR_FORCE=1` forces it, `PORTSCOPE_NO_EMOJI=1` disables emoji.
JSON and CSV never contain color or emoji.

## Actions

| Flag | Meaning |
|---|---|
| `-w`, `--watch SECS` | redraw every SECS seconds (0.2 to 3600) |
| `--kill` | kill the owners of the matched sockets; requires a query or state filter |
| `-y`, `--yes` | skip the confirmation prompt |

`--kill` never targets PID 0, 1, 4 or portscope itself and cannot be combined with `--watch`.

## Recipes

```bash
# Why is my dev server port busy?
portscope 3000

# Everything a process listens on
portscope name:postgres -l

# Services reachable from outside the machine
portscope -l --sort name | grep ALL-IF        # table mode
portscope -l -f json | jq '.sockets[] | select(.local_exposure=="all_interfaces") | {port:.local.port, p:.processes[0].name}'

# Connections to a remote port (outgoing HTTPS)
portscope 443 -R -e --wide

# CLOSE_WAIT leak hunting
portscope -s close-wait --sort name

# Biggest memory owners among listeners
portscope -l --wide --sort memory --reverse --limit 10 -f table

# Script: is the port free?
if portscope 8080 > /dev/null 2>&1; then echo busy; else echo free; fi

# Kill and free a port without a prompt
portscope 8080 --kill --yes
```

## Exit codes

`0` matches found, `1` nothing matched, `2` error or invalid usage.


## 👤 Author
        
[Hadi Cahyadi](mailto:cumulus13@gmail.com)
    

[![Buy Me a Coffee](https://www.buymeacoffee.com/assets/img/custom_images/orange_img.png)](https://www.buymeacoffee.com/cumulus13)

[![Donate via Ko-fi](https://ko-fi.com/img/githubbutton_sm.svg)](https://ko-fi.com/cumulus13)
 
[Support me on Patreon](https://www.patreon.com/cumulus13)