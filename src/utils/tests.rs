//! Unit tests for utility functions

use crate::utils::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_discovery_progress_bar_creation() {
        let bar = create_discovery_progress_bar();

        // Test that the bar is created and has expected properties
        assert!(!bar.is_finished());

        // Clean up
        bar.finish();
    }

    #[test]
    fn test_processing_progress_bar_creation() {
        let total = 100u64;
        let bar = create_processing_progress_bar(total);

        // Test that the bar is created with correct total
        assert_eq!(bar.length(), Some(total));
        assert_eq!(bar.position(), 0);
        assert!(!bar.is_finished());

        // Clean up
        bar.finish();
    }

    #[test]
    fn test_update_progress_bar() {
        let bar = create_processing_progress_bar(10);

        // Test updating with batch size
        update_progress_bar(&bar, 5, 10); // Should not update (5 % 10 != 0)
        assert_eq!(bar.position(), 0);

        update_progress_bar(&bar, 10, 10); // Should update (10 % 10 == 0)
        assert_eq!(bar.position(), 10);

        // Clean up
        bar.finish();
    }

    #[test]
    fn test_update_progress_bar_final() {
        let bar = create_processing_progress_bar(5);

        // Test final update (should always update when current equals total)
        update_progress_bar(&bar, 5, 100); // Even with large batch size
        assert_eq!(bar.position(), 5);

        // Clean up
        bar.finish();
    }

    #[test]
    fn test_progress_bar_styles() {
        let discovery = create_discovery_progress_bar();
        let processing = create_processing_progress_bar(1);

        // Both bars should be different types (spinner vs bar)
        // We can't directly test the style, but we can test they're functional
        discovery.set_message("Test discovery");
        processing.set_message("Test processing");

        discovery.finish();
        processing.finish();
    }
}
