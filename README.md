# File Indexer

A Rust utility for recursively indexing files in directories with proper error handling and non-recursion implementation.

## Features

- **Non-recursive directory traversal** using explicit stack approach
- **Custom error types** with `thiserror` for better error handling
- **Modular architecture** with separate modules for models, indexing, and errors
- **Memory efficient** - avoids stack overflow on deep directory trees

## Project Structure

```
src/
├── main.rs      # Entry point and program execution
├── models.rs    # FileEntry data structure
├── indexer.rs   # Core directory indexing logic
└── error.rs     # Custom error types and Result alias
```

## Usage

```bash
cargo run
```

This will index all files in the current directory and print each `FileEntry` with its path and size.

## Example Output

```
FileEntry { path: "./main.rs", size: 269 }
FileEntry { path: "./models.rs", size: 109 }
FileEntry { path: "./indexer.rs", size: 975 }
FileEntry { path: "./error.rs", size: 364 }
```

## Dependencies

- `thiserror` - For custom error type implementation
- `ignore` - Currently included but unused in core functionality

## Error Handling

The project uses custom error types with these variants:

- `Io` - Wraps standard IO errors automatically
- `PathNotFound` - For non-existent directory paths
- `DirectoryAccess` - For permission or access issues

## Implementation Details

- **Non-recursive**: Uses an explicit `Vec<PathBuf>` stack to track directories
- **Depth-first traversal**: LIFO stack behavior matches recursive implementation
- **Memory safe**: No risk of stack overflow on deeply nested directories
- **Error propagation**: Custom error types provide better context than raw `io::Error`

## Future Enhancements

- File filtering by extension or size
- Parallel processing with Rayon
- Configuration options for traversal depth
- Symlink detection and handling
- Output in different formats (JSON, CSV, etc.)

## License

This project is open source and available under the MIT License.