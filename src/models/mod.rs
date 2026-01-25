//! Data models for file entries and related structures
//!
//! This module contains the core data structures used throughout
//! the file indexer, including the main FileEntry struct.

pub mod entry;
#[cfg(test)]
mod tests;

pub use entry::FileEntry;
