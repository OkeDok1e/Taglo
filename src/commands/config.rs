use crate::config::AppConfig;
use std::error::Error;

fn format_limit(limit: Option<usize>) -> String {
    match limit {
        Some(n) => n.to_string(),
        None => "uncapped".to_string(),
    }
}

fn parse_limit(raw: &str) -> Result<Option<usize>, Box<dyn Error>> {
    let trimmed = raw.trim();
    if matches!(
        trimmed.to_ascii_lowercase().as_str(),
        "none" | "uncapped" | "unlimited"
    ) {
        return Ok(None);
    }

    let value: usize = trimmed.parse().map_err(|_| {
        format!("Invalid limit '{trimmed}'. Use a non-negative integer or 'uncapped'.")
    })?;

    Ok(Some(value))
}

fn print_config(config: &AppConfig) {
    if let Some(path) = AppConfig::config_path() {
        println!("Config path: {}", path.display());
    }
    println!("Limits:");
    println!("  genres:  {}", format_limit(config.limits.max_genres));
    println!("  artists: {}", format_limit(config.limits.max_artists));
    println!("  albums:  {}", format_limit(config.limits.max_albums));
    println!("  titles:  {}", format_limit(config.limits.max_titles));
}

pub fn run(args: Vec<String>) -> Result<(), Box<dyn Error>> {
    let mut config = AppConfig::load()?;
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();

    match arg_refs.as_slice() {
        // `taglo config` or `taglo config show`
        [] | ["show" | "list"] => {
            print_config(&config);
            return Ok(());
        }

        // `taglo config path`
        ["path"] => {
            let path = AppConfig::config_path()
                .ok_or("Could not determine configuration directory for this platform.")?;
            println!("{}", path.display());
            return Ok(());
        }

        // `taglo config reset`
        ["reset"] => {
            config = AppConfig::default();
            let saved_path = config.save()?;
            println!("Reset all limits to uncapped ({})", saved_path.display());
        }

        // `taglo config set <target> <value>`
        ["set", target, value] => {
            let parsed = parse_limit(value)?;
            match target.to_ascii_lowercase().as_str() {
                "genre" | "genres" | "max_genres" => config.limits.max_genres = parsed,
                "artist" | "artists" | "max_artists" => config.limits.max_artists = parsed,
                "album" | "albums" | "max_albums" => config.limits.max_albums = parsed,
                "title" | "titles" | "max_titles" => config.limits.max_titles = parsed,
                "all" => {
                    config.limits.max_genres = parsed;
                    config.limits.max_artists = parsed;
                    config.limits.max_albums = parsed;
                    config.limits.max_titles = parsed;
                }
                other => {
                    return Err(format!(
                        "Unknown setting '{other}'. Expected: genres, artists, albums, titles, or all."
                    )
                    .into());
                }
            }

            let saved_path = config.save()?;
            println!("Saved config to {}", saved_path.display());
            print_config(&config);
        }

        _ => {
            eprintln!("Usage: taglo config                                  (show current limits)");
            eprintln!("       taglo config path                             (print config file path)");
            eprintln!("       taglo config set <field|all> <number|uncapped> (update limit)");
            eprintln!("       taglo config reset                            (set all to uncapped)");
            return Err("Invalid arguments for config command.".into());
        }
    }

    Ok(())
}
