//! Command line front end for the timezone offset reporter.

mod parse;
mod zones;

use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

fn usage() -> String {
    format!(
        "usage: {} <ZONE>... [--at <INSTANT>]\n\n\
         Prints the UTC offset and local wall time for each zone.\n\n\
         options:\n  \
         --at <INSTANT>  ISO-8601 UTC instant, e.g. 2024-03-31T01:30Z (default: now)\n  \
         --list          print the built-in zone names and exit\n  \
         -h, --help      show this help\n\n\
         exit codes: 0 success, 2 bad arguments or unknown zone",
        env!("CARGO_PKG_NAME")
    )
}

fn main() -> ExitCode {
    match run(std::env::args().skip(1).collect()) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: Vec<String>) -> Result<ExitCode, String> {
    let mut requested: Vec<String> = Vec::new();
    let mut at: Option<String> = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--at" => {
                index += 1;
                let value = args.get(index).ok_or("--at needs a value")?;
                at = Some(value.clone());
            }
            "--list" => {
                for name in zones::zone_names() {
                    println!("{name}");
                }
                return Ok(ExitCode::SUCCESS);
            }
            "-h" | "--help" => {
                println!("{}", usage());
                return Ok(ExitCode::SUCCESS);
            }
            other if other.starts_with('-') => return Err(format!("unknown flag {other}")),
            zone => requested.push(zone.to_string()),
        }
        index += 1;
    }
    if requested.is_empty() {
        return Err("no zones given; run --list to see the built-in zones".to_string());
    }
    let epoch = match at {
        Some(text) => parse::parse_instant(&text)?,
        None => SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| "system clock is before 1970")?
            .as_secs() as i64,
    };
    println!("instant {} UTC", parse::format_local(epoch, 0));
    for zone in &requested {
        let offset = zones::offset_for(zone, epoch)?;
        println!(
            "{zone:<20} {:>6}  {} local",
            parse::format_offset(offset),
            parse::format_local(epoch, offset)
        );
    }
    Ok(ExitCode::SUCCESS)
}
