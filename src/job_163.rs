use std::{env, process::ExitCode};

/// Format whole seconds as HH:MM:SS, keeping total hours even past 24.
pub fn format_duration(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = seconds / 60 % 60;
    let seconds = seconds % 60;
    format!("{hours:02}:{minutes:02}:{seconds:02}")
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let seconds = args.next().and_then(|arg| arg.to_str()?.parse().ok());
    let (Some(seconds), None) = (seconds, args.next()) else {
        eprintln!("Usage: job_163 <seconds> (a nonnegative whole number)");
        return ExitCode::from(2);
    };
    println!("{}", format_duration(seconds));
    ExitCode::SUCCESS
}
