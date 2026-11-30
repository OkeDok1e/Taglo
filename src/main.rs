mod commands;

use std::env;
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let command = args
        .next()
        .ok_or("Usage: cargo run -- <command> <path/to/song> [args...]")?;
    let file_path = args
        .next()
        .ok_or("Usage: cargo run -- <command> <path/to/song> [args...]")?;
    let rest: Vec<String> = args.collect();

    match command.as_str() {
        "title" => {
            let value = rest.into_iter().next();
            commands::title::run(&file_path, value)?
        }
        "artist" => {
            let value = rest.into_iter().next();
            commands::artist::run(&file_path, value)?
        }
        "genre" => commands::genre::run(&file_path, rest)?,
        other => return Err(format!("Unknown command: {other}").into()),
    }

    Ok(())
}
