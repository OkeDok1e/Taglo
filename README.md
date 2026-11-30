# TuneTagger

A lightweight command-line tool written in Rust for viewing and editing audio file metadata tags, built on top of the [`lofty`](https://crates.io/crates/lofty) crate.

> **Status: Early Development & Learning Project**
> TuneTagger is actively under development as a personal project to learn Rust, CLI design, and audio metadata handling. Expect rough edges, evolving command syntax, and frequent updates as new tag commands are implemented.

## Features

- Read and update metadata tags directly from the terminal
- Manage multiple genre entries per audio file without overwriting existing tags
- Case-insensitive matching for replacing or removing existing genres

## Getting Started

### Prerequisites

- [Rust and Cargo](https://www.rust-lang.org/tools/install) installed on your system

### Build from Source

```bash
git clone [https://github.com/OkeDok1e/TuneTagger.git](https://github.com/OkeDok1e/TuneTagger.git)
cd TuneTagger
cargo build
```

```

```

### Install from GitHub via cargo

```bash
cargo install --git [https://github.com/OkeDok1e/TuneTagger.git](https://github.com/OkeDok1e/TuneTagger.git)
```

### Update or uninstall

```bash
# Update
cargo install --git [https://github.com/OkeDok1e/TuneTagger.git](https://github.com/OkeDok1e/TuneTagger.git) --force

# Uninstall
cargo uninstall TuneTagger
```

```

```
