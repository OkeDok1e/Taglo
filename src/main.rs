mod commands;

use std::env;
use std::error::Error;
use std::process;

fn main() {
    if let Err(err) = try_main() {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}

fn try_main() -> Result<(), Box<dyn Error>> {
    let mut args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        return commands::help::run(Vec::new());
    }

    let command = args.remove(0);

    match command.as_str() {
        "help" | "--help" | "-h" => commands::help::run(args),
        "genre" => {
            if args.is_empty() {
                return Err("Missing <file_path> for genre command.".into());
            }
            let file_path = args.remove(0);
            commands::genre::run(&file_path, args)
        }
        "artist" => {
            if args.is_empty() {
                return Err("Missing <file_path> for artist command.".into());
            }
            let file_path = args.remove(0);
            let new_artist = match args.len() {
                0 => None,
                1 => Some(args.remove(0)),
                _ => return Err("Too many arguments for artist command.".into()),
            };
            commands::artist::run(&file_path, new_artist)
        }
        "title" => {
            if args.is_empty() {
                return Err("Missing <file_path> for title command.".into());
            }
            let file_path = args.remove(0);
            let new_title = match args.len() {
                0 => None,
                1 => Some(args.remove(0)),
                _ => return Err("Too many arguments for title command.".into()),
            };
            commands::title::run(&file_path, new_title)
        }
        "album" => {
            if args.is_empty() {
                return Err("Missing <file_path> for album command.".into());
            }
            let file_path = args.remove(0);
            let new_album = match args.len() {
                0 => None,
                1 => Some(args.remove(0)),
                _ => return Err("Too many arguments for album command".into()),
            };
            commands::album::run(&file_path, new_album)
        }
        _ => {
            eprintln!("Unknown command: '{command}'\n");
            commands::help::run(Vec::new())?;
            Err("Invalid command.".into())
        }
    }
}
