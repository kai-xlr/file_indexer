# File Indexer [![Crates.io](https://img.shields.io/crates/v/file_indexer)](https://crates.io/crates/file_indexer) [![Documentation](https://docs.rs/file_indexer/badge.svg)](https://docs.rs/file_indexer) [![Build Status](https://github.com/yourusername/file_indexer/workflows/CI/badge.svg)](https://github.com/yourusername/file_indexer/actions)

A high-performance, configurable file indexing utility written in Rust that efficiently walks directory trees and collects comprehensive file metadata while respecting `.gitignore` rules and other filtering patterns.

## ✨ Features

- 🚀 **High Performance**: Parallel processing support for large directories
- 📁 **Configurable Traversal**: Depth limits, hidden file inclusion, symlink following
- 🎯 **Git-Aware**: Automatically respects `.gitignore` and other ignore patterns
- 📊 **Multiple Outputs**: Human-readable text and structured JSON formats
- 🔍 **Rich Metadata**: File size, modification times, permissions, file type detection
- 📈 **Progress Tracking**: Visual progress bars for long-running operations
- 🛡️ **Robust Error Handling**: Graceful error recovery with detailed warnings
- 🧪 **Well-Tested**: Comprehensive unit and integration test suite
- 📚 **Fully Documented**: Complete API documentation with examples

## 🚀 Quick Start

### Installation

```bash
# Install from crates.io
cargo install file_indexer

# Or build from source
git clone https://github.com/yourusername/file_indexer
cd file_indexer
cargo build --release
```

### Basic Usage

```bash
# Index files in current directory
file_indexer

# Index specific directory
file_indexer /path/to/directory

# Include hidden files and use parallel processing
file_indexer --hidden --parallel /path/to/directory

# Output as JSON with depth limit
file_indexer --format json --max-depth 3 /path/to/directory
```

## 📖 Detailed Usage

### CLI Options

| Option | Short | Long | Description | Default |
|---------|--------|--------|-------------|----------|
| Path | | `--path` | Directory to index | Current directory |
| Hidden files | `-a` | `--all` | Include hidden files | `false` |
| Max depth | `-d` | `--max-depth` | Maximum recursion depth | Unlimited |
| Follow symlinks | `-L` | `--follow-symlinks` | Follow symbolic links | `false` |
| Parallel | `-p` | `--parallel` | Use parallel processing | `false` |
| Format | `-f` | `--format` | Output format (`text`/`json`) | `text` |

### Examples

```bash
# Basic indexing
file_indexer

# Comprehensive indexing with all options
file_indexer /home/user/documents \
  --hidden \
  --max-depth 5 \
  --follow-symlinks \
  --parallel \
  --format json

# Quick scan of current directory, JSON output
file_indexer --format json .

# Parallel processing with hidden files
file_indexer --all --parallel ~/projects

# Limited depth scan, symlinks enabled
file_indexer --max-depth 2 --follow-symlinks /usr/local
```

## 📊 Output Formats

### Text Format
Human-readable output showing:
```
Found 42 files
./src/main.rs: 1024 bytes (modified: 2024-01-15 10:30:00)
./README.md: 2048 bytes [modified: 2024-01-14 15:45:22]
./.env: 256 bytes [hidden]
./scripts/build.sh: 512 bytes [exec] [modified: 2024-01-13 09:20:00]
```

### JSON Format
Structured data perfect for programmatic use:
```json
[
  {
    "path": "/home/user/project/src/main.rs",
    "size": 1024,
    "modified": "2024-01-15T10:30:00Z",
    "is_hidden": false,
    "is_executable": false
  },
  {
    "path": "/home/user/project/README.md", 
    "size": 2048,
    "modified": "2024-01-14T15:45:22Z",
    "is_hidden": false,
    "is_executable": false
  }
]
```

## 🔧 Library Usage

The `file_indexer` crate can also be used as a library:

```rust
use file_indexer::{Indexer, Result};
use std::path::Path;

fn main() -> Result<()> {
    // Create indexer with custom configuration
    let indexer = Indexer::new()
        .with_hidden(true)
        .with_max_depth(5)
        .with_follow_symlinks(false);
    
    // Index directory
    let entries = indexer.index_parallel("/path/to/directory")?;
    
    println!("Found {} files", entries.len());
    for entry in entries {
        println!("{}: {} bytes", entry.path.display(), entry.size);
    }
    
    Ok(())
}
```

## 🏎️ Performance

The indexer is optimized for performance with:

- **Parallel Processing**: Utilizes all available CPU cores for metadata extraction
- **Memory Efficiency**: Pre-allocated collections and minimal allocations
- **Smart Discovery**: Two-phase approach minimizes redundant operations

### Benchmarks (representative results)

| File Count | Sequential | Parallel | Speedup |
|------------|-------------|-----------|----------|
| 100 | 16ms | 27ms | 0.6x |
| 1,000 | 49ms | 55ms | 0.9x |
| 10,000 | 650ms | 188ms | 3.5x |

*Note: Performance varies by system, file system, and file characteristics.*

## 🧪 Testing

The project includes comprehensive testing:

```bash
# Run all tests
cargo test

# Run with benchmarks
cargo test --test benchmarks -- --nocapture

# Run unit tests only
cargo test --lib

# Run integration tests
cargo test --test integration_tests
```

Test coverage includes:
- ✅ 27 unit tests
- ✅ 8 integration tests  
- ✅ 8 performance benchmarks
- ✅ 6 documentation examples

## 📚 Dependencies

- `clap` - Command-line argument parsing
- `ignore` - Gitignore-aware directory walking
- `serde` & `serde_json` - JSON serialization
- `thiserror` - Custom error handling
- `rayon` - Parallel data processing
- `indicatif` - Progress indication

## 🔨 Development

```bash
# Clone repository
git clone https://github.com/yourusername/file_indexer
cd file_indexer

# Install development dependencies
cargo build

# Run tests
cargo test

# Check code quality
cargo clippy
cargo fmt

# Build release version
cargo build --release
```

## 📋 Requirements

- Rust 1.91.0 or later
- Supported platforms: Linux, macOS, Windows

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request. For major changes, please open an issue first to discuss what you would like to change.

## 📞 Support

If you encounter any issues or have questions:

1. Check the [documentation](https://docs.rs/file_indexer)
2. Search existing [GitHub issues](https://github.com/yourusername/file_indexer/issues)
3. Create a new issue with detailed information

---

**File Indexer** - Efficient, reliable, and feature-rich file system indexing for Rust.