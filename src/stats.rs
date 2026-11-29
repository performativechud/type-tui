/// Computes words per minute from correct character count and elapsed time.
///
/// WPM formula: `(correct_chars / 5) / elapsed_minutes`.
/// Returns `0.0` when elapsed seconds is zero to avoid division by zero.
pub fn wpm(correct_chars: usize, elapsed_seconds: f64) -> f64 {
    if elapsed_seconds == 0.0 {
        return 0.0;
    }
    let minutes = elapsed_seconds / 60.0;
    (correct_chars as f64 / 5.0) / minutes
}

/// Computes accuracy as a percentage.
///
/// Returns `0.0` when no characters have been typed to avoid division by zero.
pub fn accuracy(correct_chars: usize, total_typed: usize) -> f64 {
    if total_typed == 0 {
        return 0.0;
    }
    (correct_chars as f64 / total_typed as f64) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wpm_zero_elapsed_guards() {
        assert_eq!(wpm(100, 0.0), 0.0);
        assert_eq!(wpm(0, 0.0), 0.0);
    }

    #[test]
    fn wpm_basic_calculation() {
        // 60 correct chars in 1 minute = (60/5)/1 = 12 WPM
        assert!((wpm(60, 60.0) - 12.0).abs() < f64::EPSILON);
    }

    #[test]
    fn wpm_half_minute_calculation() {
        // 30 correct chars in 30 seconds = (30/5)/0.5 = 12 WPM
        assert!((wpm(30, 30.0) - 12.0).abs() < f64::EPSILON);
    }

    #[test]
    fn accuracy_zero_total_guards() {
        assert_eq!(accuracy(0, 0), 0.0);
    }

    #[test]
    fn accuracy_perfect() {
        assert!((accuracy(50, 50) - 100.0).abs() < f64::EPSILON);
    }

    #[test]
    fn accuracy_partial() {
        assert!((accuracy(45, 50) - 90.0).abs() < f64::EPSILON);
    }

    #[test]
    fn accuracy_all_wrong() {
        assert!((accuracy(0, 10) - 0.0).abs() < f64::EPSILON);
    }
}
