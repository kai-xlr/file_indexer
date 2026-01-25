//! File Indexer - A fast, configurable file system indexing tool
//!
//! This library provides functionality to index directories and extract
//! file metadata with support for parallel processing, progress tracking,
//! and configurable options.
//!
//! # Features
//!
//! - Parallel and sequential indexing modes
//! - Configurable depth limits and file filtering
//! - Progress tracking with visual indicators
//! - Support for hidden files and symbolic links
//! - Comprehensive file metadata extraction
//!
//! # Example
//!
//! ```rust
//! use file_indexer::indexer::Indexer;
//!
//! // Create an indexer with custom settings
//! let indexer = Indexer::new()
//!     .with_hidden(true)
//!     .with_max_depth(5)
//!     .with_follow_symlinks(false);
//!
//! // Index a directory
//! let entries = indexer.index_parallel("/path/to/directory")?;
//! println!("Found {} files", entries.len());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

pub mod cli;
pub mod error;
pub mod indexer;
pub mod models;
pub mod utils;
