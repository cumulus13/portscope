//! Command line definition (clap derive).

use crate::analysis::SortKey;
use crate::filter::{parse_selector, Filter, Selector};
use crate::model::ConnState;
use clap::{Parser, ValueEnum};
use clap_color_help::default_styles;

const AFTER_HELP: &str = "\
QUERY SYNTAX (several queries are OR-ed together):
  8080 | :8080        local port
  3000-3100          local port range
  pid:1234           owning process id
  nginx | name:nginx process name or executable path (substring, case-insensitive)
  cmd:http.server    command line substring
  user:hadi          owning user
  127.0.0.1 | addr:::1   local or remote IP address

EXAMPLES:
  portscope                      everything, as a table
  portscope 23054                who owns port 23054? (detailed card)
  portscope 3000-3100 -l         listening sockets in a port range
  portscope nginx --wide         all sockets of nginx with user/memory/path
  portscope -e -t --sort name    established TCP connections by process
  portscope 443 -R               also match connections *to* remote port 443
  portscope -u -6                UDP over IPv6 only
  portscope 8080 --format json   machine readable output
  portscope 8080 --kill          kill whatever owns port 8080 (asks first)
  portscope -l -w 2              live view, refreshed every 2 seconds

EXIT CODES: 0 = matches found, 1 = nothing matched, 2 = error / bad usage.";

/// Output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// Cards for small results, table for large ones.
    Auto,
    /// Detailed card per socket.
    Cards,
    /// Compact table.
    Table,
    /// JSON report.
    Json,
    /// CSV, one row per socket.
    Csv,
}

/// When to use ANSI colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ColorWhen {
    /// Color only when stdout is a terminal and `NO_COLOR` is unset.
    Auto,
    /// Always emit colors.
    Always,
    /// Never emit colors.
    Never,
}

/// Sort column (CLI spelling).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum SortArg {
    /// Local port.
    Port,
    /// Process id.
    Pid,
    /// Protocol.
    Proto,
    /// TCP state.
    State,
    /// Process name.
    Name,
    /// Process memory.
    Memory,
}

impl From<SortArg> for SortKey {
    fn from(s: SortArg) -> Self {
        match s {
            SortArg::Port => SortKey::Port,
            SortArg::Pid => SortKey::Pid,
            SortArg::Proto => SortKey::Proto,
            SortArg::State => SortKey::State,
            SortArg::Name => SortKey::Name,
            SortArg::Memory => SortKey::Memory,
        }
    }
}

/// TCP state (CLI spelling).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum StateArg {
    /// LISTENING
    Listen,
    /// ESTABLISHED
    Established,
    /// TIME_WAIT
    TimeWait,
    /// CLOSE_WAIT
    CloseWait,
    /// SYN_SENT
    SynSent,
    /// SYN_RECEIVED
    SynRecv,
    /// FIN_WAIT_1
    FinWait1,
    /// FIN_WAIT_2
    FinWait2,
    /// CLOSING
    Closing,
    /// LAST_ACK
    LastAck,
    /// CLOSED
    Closed,
}

impl From<StateArg> for ConnState {
    fn from(s: StateArg) -> Self {
        match s {
            StateArg::Listen => ConnState::Listen,
            StateArg::Established => ConnState::Established,
            StateArg::TimeWait => ConnState::TimeWait,
            StateArg::CloseWait => ConnState::CloseWait,
            StateArg::SynSent => ConnState::SynSent,
            StateArg::SynRecv => ConnState::SynReceived,
            StateArg::FinWait1 => ConnState::FinWait1,
            StateArg::FinWait2 => ConnState::FinWait2,
            StateArg::Closing => ConnState::Closing,
            StateArg::LastAck => ConnState::LastAck,
            StateArg::Closed => ConnState::Closed,
        }
    }
}

/// Parsed command line.
#[derive(Debug, Parser)]
#[command(
    name = "portscope",
    version,
    about = "See exactly which process owns which port, with every detail, in color.",
    long_about = "portscope lists TCP/UDP sockets together with deep information about the \
owning process: executable, command line, user, parents, start time, memory and more. \
It talks to the operating system directly (no netstat parsing, no PowerShell) and runs \
on Windows, Linux and macOS.",
    after_help = AFTER_HELP,
    styles=default_styles()
)]
pub struct Cli {
    /// What to look for: port, port range, pid:N, process name, cmd:TEXT, user:NAME or an IP.
    #[arg(value_name = "QUERY", value_parser = parse_selector)]
    pub queries: Vec<Selector>,

    /// Only TCP sockets.
    #[arg(short = 't', long)]
    pub tcp: bool,
    /// Only UDP sockets.
    #[arg(short = 'u', long)]
    pub udp: bool,
    /// Only IPv4.
    #[arg(short = '4', long)]
    pub ipv4: bool,
    /// Only IPv6.
    #[arg(short = '6', long)]
    pub ipv6: bool,
    /// Only listening TCP sockets and bound UDP sockets.
    #[arg(short = 'l', long)]
    pub listening: bool,
    /// Only established TCP connections.
    #[arg(short = 'e', long)]
    pub established: bool,
    /// Only these TCP states (comma separated or repeated).
    #[arg(short = 's', long = "state", value_enum, value_delimiter = ',')]
    pub states: Vec<StateArg>,
    /// Port queries also match the remote port of a connection.
    #[arg(short = 'R', long = "remote-port")]
    pub remote_port: bool,

    /// Output format.
    #[arg(short = 'f', long, value_enum, default_value_t = Format::Auto)]
    pub format: Format,
    /// Add user, memory, uptime and executable columns to the table.
    #[arg(long)]
    pub wide: bool,
    /// Sort column.
    #[arg(long, value_enum, default_value_t = SortArg::Port)]
    pub sort: SortArg,
    /// Reverse the sort order.
    #[arg(long)]
    pub reverse: bool,
    /// Show at most N sockets.
    #[arg(long, value_name = "N")]
    pub limit: Option<usize>,
    /// Hide the summary footer.
    #[arg(long)]
    pub no_summary: bool,

    /// When to colorize output.
    #[arg(long, value_enum, default_value_t = ColorWhen::Auto)]
    pub color: ColorWhen,
    /// Use plain ASCII markers instead of emoji.
    #[arg(long)]
    pub no_emoji: bool,

    /// Refresh continuously every SECS seconds (Ctrl+C to stop).
    #[arg(short = 'w', long, value_name = "SECS")]
    pub watch: Option<f64>,
    /// Kill the processes owning the matched sockets (asks for confirmation).
    #[arg(long)]
    pub kill: bool,
    /// Do not ask for confirmation before --kill.
    #[arg(short = 'y', long)]
    pub yes: bool,
}

impl Cli {
    /// Build the filter described by the flags and queries.
    pub fn filter(&self) -> Filter {
        Filter {
            selectors: self.queries.clone(),
            tcp: self.tcp,
            udp: self.udp,
            ipv4: self.ipv4,
            ipv6: self.ipv6,
            listening: self.listening,
            established: self.established,
            states: self.states.iter().map(|s| ConnState::from(*s)).collect(),
            include_remote: self.remote_port,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn cli_definition_is_valid() {
        Cli::command().debug_assert();
    }

    #[test]
    fn parses_mixed_arguments() {
        let cli = Cli::try_parse_from([
            "portscope",
            "8080",
            "nginx",
            "-t",
            "-l",
            "--sort",
            "pid",
            "-s",
            "listen,established",
        ])
        .unwrap();
        assert_eq!(cli.queries.len(), 2);
        assert!(cli.tcp && cli.listening);
        assert_eq!(cli.states.len(), 2);
        assert_eq!(cli.sort, SortArg::Pid);
    }

    #[test]
    fn rejects_bad_query() {
        assert!(Cli::try_parse_from(["portscope", "99999"]).is_err());
    }
}
