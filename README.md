# Taglo

A lightweight command-line tool written in Rust for viewing and editing audio file metadata tags, built on top of the [`lofty`](https://crates.io/crates/lofty) crate.

> **Status: Early Development & Learning Project**
> Taglo is actively under development as a personal project to learn Rust, CLI design, and audio metadata handling. Expect rough edges, evolving command syntax, and frequent updates as new tag commands are implemented.

## Features

- Read and update metadata tags directly from the terminal
- Manage multiple genre entries per audio file (up to 5 genres) without overwriting existing tags
- Case-insensitive matching for replacing or removing existing genres

## Getting Started

### Prerequisites

- [Rust and Cargo](https://www.rust-lang.org/tools/install) installed on your system
- Ensure `~/.cargo/bin` is in your system `PATH` so you can run `Taglo` from any directory:
  ```bash
  export PATH="$HOME/.cargo/bin:$PATH"
  ```

### Install from GitHub via Cargo

Install `Taglo` directly from GitHub using Cargo:

```bash
cargo install --git [https://github.com/OkeDok1e/Taglo.git](https://github.com/OkeDok1e/Taglo.git)
```

### Update or Uninstall

```bash
# Update
cargo install --git [https://github.com/OkeDok1e/Taglo.git](https://github.com/OkeDok1e/Taglo.git) --force

# Uninstall
cargo uninstall Taglo
```

### Build from Source

```bash
git clone [https://github.com/OkeDok1e/Taglo.git](https://github.com/OkeDok1e/Taglo.git)
cd Taglo
cargo build
```

## Usage

You can run commands directly with `Taglo <command> ...` after installing, or via `cargo run -- <command> ...` during local development.

### Genre Management (`genre`)

Manage up to 5 genre entries stored on an audio file:

| Action              | Command                                               | Description                                               |
| :------------------ | :---------------------------------------------------- | :-------------------------------------------------------- |
| **List genres**     | `Taglo genre <file_path>`                             | Displays all genres currently saved on the file           |
| **Add a genre**     | `Taglo genre <file_path> "<new_genre>"`               | Appends a new genre (up to a maximum of 5)                |
| **Replace a genre** | `Taglo genre <file_path> "<old_genre>" "<new_genre>"` | Replaces an existing genre (case-insensitive)             |
| **Delete by name**  | `Taglo genre <file_path> delete "<genre_name>"`       | Removes a matching genre (`remove` also works)            |
| **Delete by index** | `Taglo genre <file_path> delete <number>`             | Removes the genre at the 1-based index shown when listing |

#### Examples

```bash
# List current genres on a track
Taglo genre song.opus

# Add genres
Taglo genre song.opus "Electronic"
Taglo genre song.opus "Synthwave"

# Replace an existing genre
Taglo genre song.opus "Synthwave" "Retrowave"

# Remove a genre by name or list number
Taglo genre song.opus delete "Electronic"
Taglo genre song.opus delete 1
```

## Roadmap

- [x] `genre` — Full CRUD support (list, add, replace, delete)
- [ ] `artist` — View and edit artist metadata
- [ ] `title` — View and edit track title metadata
- [ ] Batch file / directory tagging support
