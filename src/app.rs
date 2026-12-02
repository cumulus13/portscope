//! Program flow: parse → collect → filter → sort → render → (optionally) kill.

use crate::analysis::{sort_records, summarize};
use crate::cli::{Cli, ColorWhen, Format};
use crate::collect::{kill_pids, snapshot, Snapshot};
use crate::error::{Error, Result};
use crate::model::SocketRecord;
use crate::render::{render_banner, render_cards, render_csv, render_json, render_summary, render_table};
use crate::style::{palette, Painter};
use clap::Parser;
use clap_version_flag::colorful_version;
use std::ffi::OsString;
use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;
use std::time::Duration;

/// Everything produced by one collect-filter-sort pass.
struct View {
    snap: Snapshot,
    shown: Vec<SocketRecord>,
    hidden: usize,
}

/// Run the program with the given argument vector and return the exit code.
///
/// Exit codes: `0` matches found, `1` nothing matched, `2` error or bad usage.
pub fn run<I, T>(args: I) -> ExitCode
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 2 && (args[1] == "-V" || args[1] == "--version") {
        let version = colorful_version!();
        version.print_and_exit();
    }
    let cli = Cli::parse_from(args);
    let painter = make_painter(&cli);
    match execute(&cli, &painter) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("{} {e}", painter.paint("error:", palette::BAD));
            ExitCode::from(2)
        }
    }
}

/// Enable ANSI/VT escape processing on legacy Windows consoles.
#[cfg(windows)]
fn ansi_ok() -> bool {
    enable_ansi_support::enable_ansi_support().is_ok()
}

/// Unix terminals understand ANSI escapes natively.
#[cfg(not(windows))]
fn ansi_ok() -> bool {
    true
}

fn make_painter(cli: &Cli) -> Painter {
    let machine = matches!(cli.format, Format::Json | Format::Csv);
    let mut color = !machine
        && match cli.color {
            ColorWhen::Always => true,
            ColorWhen::Never => false,
            ColorWhen::Auto => {
                let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
                let force = std::env::var("CLICOLOR_FORCE").is_ok_and(|v| v != "0");
                let dumb = std::env::var("TERM").is_ok_and(|t| t == "dumb");
                !no_color && (force || (io::stdout().is_terminal() && !dumb))
            }
        };
    if color && !ansi_ok() && cli.color == ColorWhen::Auto {
        color = false;
    }
    let emoji = !cli.no_emoji && !machine && std::env::var_os("PORTSCOPE_NO_EMOJI").is_none();
    Painter::new(color, emoji)
}

fn execute(cli: &Cli, painter: &Painter) -> Result<ExitCode> {
    if cli.kill && cli.queries.is_empty() && !(cli.listening || cli.established || !cli.states.is_empty()) {
        return Err(Error::Usage(
            "--kill needs at least one query (port, pid:N, name) so it cannot kill everything by accident"
                .into(),
        ));
    }
    if cli.kill && cli.watch.is_some() {
        return Err(Error::Usage("--kill cannot be combined with --watch".into()));
    }
    if let Some(secs) = cli.watch {
        if !(0.2..=3600.0).contains(&secs) {
            return Err(Error::Usage("--watch must be between 0.2 and 3600 seconds".into()));
        }
        return watch_loop(cli, painter, secs);
    }

    let view = build_view(cli)?;
    emit(&render_view(cli, painter, &view)?)?;

    if cli.kill && !view.shown.is_empty() {
        kill_flow(&view.shown, painter, cli.yes)?;
    }
    Ok(if view.shown.is_empty() { ExitCode::from(1) } else { ExitCode::SUCCESS })
}

fn build_view(cli: &Cli) -> Result<View> {
    let filter = cli.filter();
    let snap = snapshot()?;
    let mut shown: Vec<SocketRecord> = snap.records.iter().filter(|r| filter.matches(r)).cloned().collect();
    sort_records(&mut shown, cli.sort.into(), cli.reverse);
    let mut hidden = 0;
    if let Some(limit) = cli.limit {
        if shown.len() > limit {
            hidden = shown.len() - limit;
            shown.truncate(limit);
        }
    }
    Ok(View { snap, shown, hidden })
}

fn render_view(cli: &Cli, p: &Painter, view: &View) -> Result<String> {
    let summary = summarize(&view.shown);
    match cli.format {
        Format::Json => return render_json(&view.shown, &summary, &view.snap),
        Format::Csv => return Ok(render_csv(&view.shown)),
        _ => {}
    }

    let mut out = render_banner(&view.snap, p);
    if view.shown.is_empty() {
        out.push_str(&format!(
            "{} {}\n",
            p.icon("🙈", "?"),
            p.paint("No sockets matched your query.", palette::WARN)
        ));
        for hint in [
            "use -R to also match remote ports of outgoing connections",
            "UDP sockets and IPv6 are included by default; check -t/-u/-4/-6 flags",
            "processes of other users may be hidden: try sudo / an Administrator terminal",
        ] {
            out.push_str(&format!("   {} {}\n", p.icon("💡", "i"), p.paint(hint, palette::MUTED)));
        }
        return Ok(out);
    }

    let use_cards = match cli.format {
        Format::Cards => true,
        Format::Table => false,
        _ => view.shown.len() <= 8,
    };
    out.push('\n');
    if use_cards {
        out.push_str(&render_cards(&view.shown, p));
    } else {
        out.push_str(&render_table(&view.shown, p, cli.wide));
        out.push('\n');
    }
    if !cli.no_summary {
        out.push_str(&render_summary(&summary, &view.snap, view.hidden, p));
    }
    Ok(out)
}

fn watch_loop(cli: &Cli, painter: &Painter, secs: f64) -> Result<ExitCode> {
    loop {
        let view = build_view(cli)?;
        let body = render_view(cli, painter, &view)?;
        let header = format!(
            "{} {}\n\n",
            painter.icon("🔄", "~"),
            painter.paint(&format!("refreshing every {secs}s · Ctrl+C to quit"), palette::MUTED)
        );
        emit(&format!("\x1b[2J\x1b[H{header}{body}"))?;
        std::thread::sleep(Duration::from_secs_f64(secs));
    }
}

fn kill_flow(records: &[SocketRecord], p: &Painter, yes: bool) -> Result<()> {
    let me = std::process::id();
    let mut targets: Vec<(u32, String)> = Vec::new();
    for r in records {
        for proc_ in &r.processes {
            if [0, 1, 4, me].contains(&proc_.pid) || targets.iter().any(|(pid, _)| *pid == proc_.pid) {
                continue;
            }
            targets.push((proc_.pid, proc_.name.clone()));
        }
    }
    if targets.is_empty() {
        emit(&format!(
            "{} nothing to kill (protected or unresolved processes are skipped)\n",
            p.icon("🛡", "-")
        ))?;
        return Ok(());
    }
    let mut msg =
        format!("\n{} {}\n", p.icon("☠️ ", "!"), p.paint("Processes that would be killed:", palette::BAD));
    for (pid, name) in &targets {
        msg.push_str(&format!(
            "   {} {}\n",
            p.paint(&pid.to_string(), palette::PID),
            p.paint(name, palette::PROC)
        ));
    }
    emit(&msg)?;

    if !yes {
        emit(&format!("{} ", p.paint(&format!("Kill {} process(es)? [y/N]", targets.len()), palette::WARN)))?;
        io::stdout().flush()?;
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        if !matches!(answer.trim().to_lowercase().as_str(), "y" | "yes") {
            emit(&format!("{} aborted, nothing was killed\n", p.icon("✋", "-")))?;
            return Ok(());
        }
    }
    let pids: Vec<u32> = targets.iter().map(|(pid, _)| *pid).collect();
    for (pid, ok) in kill_pids(&pids)? {
        let line = if ok {
            format!("{} killed {}\n", p.icon("✅", "+"), p.paint(&pid.to_string(), palette::GOOD))
        } else {
            format!(
                "{} could not kill {} (permission denied or already gone)\n",
                p.icon("❌", "x"),
                p.paint(&pid.to_string(), palette::BAD)
            )
        };
        emit(&line)?;
    }
    Ok(())
}

fn emit(s: &str) -> Result<()> {
    let mut out = io::stdout().lock();
    match out.write_all(s.as_bytes()) {
        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(e) => Err(e.into()),
        Ok(()) => Ok(()),
    }
}
