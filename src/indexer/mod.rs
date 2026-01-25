//! File system indexing functionality
//!
//! This module provides the core indexing engine with support for
//! both sequential and parallel processing modes.

pub mod core;
#[cfg(test)]
mod tests;

pub use core::Indexer;
