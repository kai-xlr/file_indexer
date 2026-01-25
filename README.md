# File Indexer

A Rust-based file indexing utility that walks directory trees and collects file metadata while respecting `.gitignore` rules.

## Features

- Command-line interface with comprehensive options
- Recursive directory traversal with configurable depth
- Respects `.gitignore` patterns automatically
- Multiple output formats (text and JSON)
- Captures comprehensive file metadata (size, modification time, permissions)
- Detects hidden and executable files (Unix support)
- Optional symlink following
- **Parallel processing support** for improved performance on large directories
- Progress indication for long-running operations
- Robust error handling with detailed warnings
- Modular architecture with reusable `Indexer` component

## Usage

```bash
# Index files in the current directory (text output)
cargo run

# Index files in a specific directory
cargo run -- /path/to/directory

# Include hidden files
cargo run -- --hidden

# Set maximum depth
cargo run -- --max-depth 3

# Follow symbolic links
cargo run -- --follow-symlinks

# Output in JSON format
cargo run -- --format json

# Combine options
cargo run -- /path/to/directory --hidden --max-depth 2 --format json

# Use parallel processing for faster indexing
cargo run -- --parallel

# Parallel processing with other options
cargo run -- /path/to/directory --parallel --hidden --format json
```

## CLI Options

- `--path` - Directory to index (defaults to current directory)
- `--hidden` - Include hidden files and directories
- `----max-depth` - Maximum recursion depth
- `--follow-symlinks` - Follow symbolic links
- `--parallel` - Use parallel processing for faster indexing
- `--format` - Output format: `text` (default) or `json`

## Output Formats

### Text Format
Displays:
- Total count of indexed files
- File paths with metadata indicators:
  - `[hidden]` - Hidden files
  - `[exec]` - Executable files
  - Modification timestamps

### JSON Format
Outputs structured JSON with all file metadata including:
- Path, size, modification time
- Hidden and executable flags
- File permissions

## Dependencies

- `clap` - For command-line argument parsing
- `ignore` - For gitignore-aware directory walking
- `serde` & `serde_json` - For JSON serialization
- `thiserror` - For custom error types
- `rayon` - For parallel data processing
- `indicatif` - For progress indication

## Building

```bash
cargo build --release
```

## License

This project uses Rust edition 2024.
