#![forbid(unsafe_code)]
mod case;
mod emit;
mod parser;

use std::fs::File;
use std::io::Read;
use std::process::ExitCode;

fn read(path: &str, limit: u64) -> Result<String, String> {
    let mut buf = String::new();
    File::open(path)
        .and_then(|file| file.take(limit + 1).read_to_string(&mut buf))
        .map_err(|err| format!("{path}: {err}"))?;
    if buf.len() as u64 > limit {
        return Err(format!("{path} exceeds {limit} bytes"));
    }
    Ok(buf)
}

fn run(args: &[String]) -> Result<String, String> {
    let usage = "usage: blasto-agreement POLICY CASE [--sweep ID FIELD MAX]";
    let [rules, data, flags @ ..] = args else {
        return Err(usage.into());
    };
    let policy = parser::parse(&read(rules, 65536)?)?;
    let case = case::parse(&read(data, 1048576)?, &policy)?;
    let sweep = match flags {
        [] => None,
        [flag, id, field, max] if flag == "--sweep" => {
            let end = max.parse::<u32>().map_err(|_| "use an integer maximum")?;
            if end > 10000 {
                return Err("choose a maximum from 0 through 10000".into());
            }
            Some((id.as_str(), field.as_str(), end))
        }
        _ => return Err(usage.into()),
    };
    emit::generate(&policy, &case, sweep)
}

fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(source) => {
            print!("{source}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}
