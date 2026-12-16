mod commands;
mod config;

use std::env;
use std::error::Error;
use std::process;

fn print_usage() {
    eprintln!("Usage: taglo <command> <file_path> [args...]");
    eprintln!("       taglo config [args...]");
    eprintln!("       taglo help [command]");
    eprintln!();
    eprintln!("Commands:");
    eprintln!("  genre  <file_path> [args...]    List, add, delete, or replace genres");
    eprintln!("  artist <file_path> [args...]    List, add, delete, or replace artists");
    eprintln!("  album  <file_path> [args...]    List, add, delete, or replace albums");
    eprintln!("  title  <file_path> [args...]    List, add, delete, or replace titles");
    eprintln!("  cover  <file_path> [image_path] Preview or replace cover art");
    eprintln!("  config [args...]                View or update metadata limit settings");
    eprintln!("  help   [command]                Show detailed help");
}

fn try_main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);

    let Some(command) = args.next() else {
        print_usage();
        return Err("Missing command.".into());
    };

    if matches!(command.as_str(), "help" | "-h" | "--help") {
        let rest: Vec<String> = args.collect();
        commands::help::run(rest)?;
        return Ok(());
    }

    if command == "config" {
        let rest: Vec<String> = args.collect();
        commands::config::run(rest)?;
        return Ok(());
    }

    let Some(file_path) = args.next() else {
        print_usage();
        return Err(format!("Missing <file_path> for '{command}' command.").into());
    };

    let rest: Vec<String> = args.collect();

    match command.as_str() {
        "genre" => commands::genre::run(&file_path, rest)?,
        "artist" => commands::artist::run(&file_path, rest)?,
        "album" => commands::album::run(&file_path, rest)?,
        "title" => commands::title::run(&file_path, rest)?,
        "cover" => commands::cover::run(&file_path, rest)?,
        other => {
            print_usage();
            return Err(format!("Unknown command: '{other}'").into());
        }
    }

    Ok(())
}

fn main() {
    if let Err(err) = try_main() {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}

