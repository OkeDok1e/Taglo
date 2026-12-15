use std::error::Error;

pub fn run(args: Vec<String>) -> Result<(), Box<dyn Error>> {
    match args.as_slice() {
        [] => print_all_help(),
        [topic] => match topic.trim().to_lowercase().as_str() {
            "genre" | "genres" => print_genre_help(),
            "artist" | "artists" => print_artist_help(),
            "title" | "titles" => print_title_help(),
            "album" | "albums" => print_album_help(),
            "config" => print_config_help(),
            "help" => print_all_help(),
            _ => {
                eprintln!("Unknown help topic: '{topic}'\n");
                print_all_help();
            }
        },
        _ => {
            eprintln!("Too many arguments for help.\n");
            print_all_help();
        }
    }

    Ok(())
}

fn print_all_help() {
    println!("Taglo - Audio metadata CLI");
    println!();
    println!("USAGE:");
    println!("  Taglo <command> <file_path> [args...]");
    println!("  Taglo config [args...]");
    println!("  Taglo help [command]");
    println!();
    println!("COMMANDS:");
    println!("  genre    List, add, replace, or delete genre tags");
    println!("  artist   List, add, replace, or delete artist tags");
    println!("  title    List, add, replace, or delete title tags");
    println!("  album    List, add, replace, or delete album tags");
    println!("  config   View or update per-field tag limits");
    println!("  help     Show this help message or details for a command");
    println!();
    println!("Run `Taglo help <command>` for detailed usage.");
}

fn print_multi_value_help(cmd: &str, singular: &str, plural: &str, config_key: &str) {
    println!("{cmd} - Manage {plural} on an audio file (cap set via `max_{config_key}`)");
    println!();
    println!("USAGE:");
    println!("  Taglo {cmd} <file_path>                   List {plural}");
    println!("  Taglo {cmd} <file_path> <new_{singular}>       Add a {singular}");
    println!("  Taglo {cmd} <file_path> <old> <new>       Replace a {singular}");
    println!("  Taglo {cmd} <file_path> delete <target>   Remove by name or 1-based index");
}

fn print_genre_help() {
    print_multi_value_help("genre", "genre", "genres", "genres");
}

fn print_artist_help() {
    print_multi_value_help("artist", "artist", "artists", "artists");
}

fn print_title_help() {
    print_multi_value_help("title", "title", "titles", "titles");
}

fn print_album_help() {
    print_multi_value_help("album", "album", "albums", "albums");
}

fn print_config_help() {
    println!("config - View or update metadata limit settings in config.toml");
    println!();
    println!("USAGE:");
    println!("  Taglo config                                     Show current limits");
    println!("  Taglo config path                                Print config file path");
    println!("  Taglo config set <field|all> <number|uncapped>  Update a limit");
    println!("  Taglo config reset                               Set all limits to uncapped");
}
