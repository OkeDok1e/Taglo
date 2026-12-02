use std::error::Error;

pub fn run(args: Vec<String>) -> Result<(), Box<dyn Error>> {
    match args.as_slice() {
        [] => print_all_help(),
        [topic] => match topic.trim().to_lowercase().as_str() {
            "genre" => print_genre_help(),
            "artist" => print_artist_help(),
            "title" => print_title_help(),
            "album" => print_album_help(),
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
    println!("  Taglo <command> [options]");
    println!("  Taglo help [command]");
    println!();
    println!("COMMANDS:");
    println!("  genre    List, add, replace, or delete genre tags (up to 5)");
    println!("  artist   View or update artist metadata");
    println!("  title    View or update track title metadata");
    println!("  album    View or update track album metadata");
    println!("  help     Show this help message or details for a command");
    println!();
    println!("Run `Taglo help <command>` for detailed usage.");
}

fn print_genre_help() {
    println!("genre - Manage genre tags on an audio file (up to 5 entries)");
    println!();
    println!("USAGE:");
    println!("  Taglo genre <file_path>                   List genres");
    println!("  Taglo genre <file_path> <new_genre>       Add a genre");
    println!("  Taglo genre <file_path> <old> <new>       Replace a genre");
    println!("  Taglo genre <file_path> delete <target>   Remove by name or 1-based index");
}

fn print_artist_help() {
    println!("artist - View or edit artist metadata");
    println!();
    println!("USAGE:");
    println!("  Taglo artist <file_path>                  List the artist");
    println!("  Taglo artist <file_path> <new artist>     Change artist")
}

fn print_title_help() {
    println!("title - View or edit track title metadata");
    println!();
    println!("USAGE:");
    println!("  Taglo title <file_path>                   List title");
    println!("  Taglo title <file path> <new title>       Change title");
}

fn print_album_help() {
    println!("album - View or edit track album metadata");
    println!();
    println!("USAGE:");
    println!("  Taglo album <file_path>                   List album");
    println!("  Taglo album <file path> <new album>       Change album");
}
