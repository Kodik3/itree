# itree

A file system tree viewer written in Rust, inspired by the classic `tree` utility.

The main motivation was a simple need: **ignore specific files and directories** by name or path while browsing a project structure.

## Features

- Tree output with Unicode box-drawing characters
- Glob patterns for ignoring files (`*.log`, `target`, `node_modules`)
- Ignore specific paths relative to the root
- Depth limit
- Hide/show dot-files
- Summary: `N directories, M files`
- Graceful error handling (unreadable directories are reported, not crashed)

## Installation

```bash
git clone https://github.com/Kodik3/itree
cd itree
cargo build --release
```

The binary will be at `target/release/itree`.

### Options

| Flag                       | Short | Description                                              |
| -------------------------- | ----- | -------------------------------------------------------- |
| `--ignore <PATTERN>...`    | `-i`  | Glob patterns to ignore by name (e.g. `*.log`, `target`) |
| `--ignore-paths <PATH>...` | `-p`  | Paths to ignore, relative to root                        |
| `--depth <N>`              | `-d`  | Limit recursion depth                                    |
| `--all`                    | `-a`  | Show hidden files and directories (dot-files)            |
| `--help`                   | `-h`  | Print help                                               |

## Dependencies

- [clap](https://github.com/clap-rs/clap) — argument parsing
- [globset](https://github.com/BurntSushi/ripgrep/tree/master/crates/globset) — glob pattern matching
