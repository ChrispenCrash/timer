mod app;
mod duration;
mod timer;
mod ui;

use app::{AppConfig, Repeat, RunOutcome};
use clap::Parser;
use std::process::ExitCode;
use timer::TimerSpec;

#[derive(Parser)]
#[command(
    name = "timer",
    version,
    about = "timer is like sleep, but with progress report",
    disable_help_subcommand = true
)]
struct Cli {
    /// Timer name (single-timer mode only)
    #[arg(short, long)]
    name: Option<String>,

    /// Fullscreen display
    #[arg(short, long)]
    fullscreen: bool,

    /// Start time format: kitchen (default) or 24h
    #[arg(long, default_value = "kitchen")]
    format: String,

    /// Run multiple timers in parallel instead of sequentially
    #[arg(short, long)]
    parallel: bool,

    /// Loop the timers. Provide a count to repeat that many times,
    /// or omit it to loop forever (e.g. `-r 2` or `-r`).
    #[arg(short, long)]
    recurrent: bool,

    /// Duration, or name:duration pairs for multiple timers
    #[arg(value_name = "DURATION")]
    args: Vec<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    let (specs, repeat) = match parse_timers(&cli.args, cli.name, cli.recurrent) {
        Ok(parsed) => parsed,
        Err(err) => {
            eprintln!("{err}");
            return ExitCode::from(1);
        }
    };

    let config = AppConfig {
        specs,
        parallel: cli.parallel,
        fullscreen: cli.fullscreen,
        time_format: cli.format,
        repeat,
    };

    match app::run(config) {
        Ok(RunOutcome::Completed) => ExitCode::SUCCESS,
        Ok(RunOutcome::Quit) => ExitCode::SUCCESS,
        Ok(RunOutcome::Interrupted) => {
            eprintln!("interrupted");
            ExitCode::from(1)
        }
        Err(err) => {
            eprintln!("{err}");
            ExitCode::from(1)
        }
    }
}

fn parse_timers(
    args: &[String],
    default_name: Option<String>,
    recurrent: bool,
) -> Result<(Vec<TimerSpec>, Repeat), String> {
    let mut repeat = if recurrent {
        Repeat::Forever
    } else {
        Repeat::Once
    };

    // In recurrent mode, a leading bare integer is the loop count.
    let mut args = args;
    if recurrent {
        if let Some(count) = args.first().and_then(|a| parse_count(a)) {
            if count == 0 {
                return Err("recurrent count must be at least 1".into());
            }
            repeat = Repeat::Times(count);
            args = &args[1..];
        }
    }

    if args.is_empty() {
        return Err("timer duration required".into());
    }

    if args.len() == 1 && !args[0].contains(':') {
        let duration = duration::parse(&args[0])?;
        validate_duration(duration)?;
        return Ok((
            vec![TimerSpec {
                name: default_name.unwrap_or_default(),
                duration,
            }],
            repeat,
        ));
    }

    let mut timers = Vec::with_capacity(args.len());
    for arg in args {
        let (name, dur_str) = arg
            .split_once(':')
            .ok_or_else(|| format!("expected name:duration format, got {arg}"))?;

        if name.is_empty() {
            return Err(format!("timer name cannot be empty in {arg}"));
        }

        let duration = duration::parse(dur_str)?;
        validate_duration(duration)?;
        timers.push(TimerSpec {
            name: name.to_string(),
            duration,
        });
    }

    Ok((timers, repeat))
}

/// Parse a bare, unsigned integer (no unit, no sign) used as a recurrence count.
/// Returns `None` for anything else so it can be treated as a timer argument.
fn parse_count(s: &str) -> Option<u64> {
    if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<u64>().ok()
}

fn validate_duration(duration: std::time::Duration) -> Result<(), String> {
    if duration.is_zero() {
        return Err("timer duration cannot be set to 0 or less".into());
    }
    Ok(())
}
