//! Common utilities used throughout the file indexer
//!
//! This module contains shared functionality for progress bars,
//! error handling, and other common operations.

use indicatif::{ProgressBar, ProgressStyle};
use std::time::Duration;

/// Creates a standardized progress bar for file discovery
///
/// # Returns
///
/// Returns a spinner-style progress bar configured for file discovery
pub fn create_discovery_progress_bar() -> ProgressBar {
    let progress = ProgressBar::new_spinner();
    progress.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.green} {msg}")
            .unwrap(),
    );
    progress.set_message("Discovering files...");
    progress.enable_steady_tick(Duration::from_millis(100));
    progress
}

/// Creates a standardized progress bar for file processing
///
/// # Arguments
///
/// * `total` - Total number of items to process
///
/// # Returns
///
/// Returns a bar-style progress bar with elapsed time and ETA
pub fn create_processing_progress_bar(total: u64) -> ProgressBar {
    let bar = ProgressBar::new(total);
    bar.set_style(
        ProgressStyle::default_bar()
            .template(
                "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} {msg} ({eta})",
            )
            .unwrap()
            .progress_chars("#>-"),
    );
    bar.set_message("Processing files");
    bar
}

/// Updates progress bar with periodic batching for performance
///
/// # Arguments
///
/// * `bar` - The progress bar to update
/// * `current` - Current position
/// * `batch_size` - Update frequency (update every N items)
pub fn update_progress_bar(bar: &ProgressBar, current: u64, batch_size: u64) {
    if current.is_multiple_of(batch_size) || current == bar.length().unwrap_or(0) {
        bar.set_position(current);
    }
}

#[cfg(test)]
mod tests;
