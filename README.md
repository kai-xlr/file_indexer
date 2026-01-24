# file_indexer

A Rust-based file indexing utility that walks directory trees and collects file metadata while respecting `.gitignore` rules.

## Features

- Recursive directory traversal with configurable depth
- Respects `.gitignore` patterns automatically
- Captures comprehensive file metadata (size, modification time, permissions)
- Detects hidden and executable files (Unix support)
- Robust error handling with detailed warnings
- Modular architecture with reusable `Indexer` component

## Usage

```bash
# Index files in the current directory
cargo run

# Index files in a specific directory
cargo run /path/to/directory
```

## Output

The tool displays:
- Total count of indexed files
- File paths with metadata indicators:
  - `[hidden]` - Hidden files
  - `[exec]` - Executable files
  - Modification timestamps

## Dependencies

- `ignore` - For gitignore-aware directory walking
- `thiserror` - For custom error types

## Building

```bash
cargo build --release
```

## License

This project uses Rust edition 2024.
