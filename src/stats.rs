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

/// Computes raw WPM from total typed characters (no accuracy penalty).
///
/// Raw WPM formula: `(total_typed_chars / 5) / elapsed_minutes`.
/// Returns `0.0` when elapsed seconds is zero to avoid division by zero.
pub fn raw_wpm(total_typed: usize, elapsed_seconds: f64) -> f64 {
    if elapsed_seconds == 0.0 {
        return 0.0;
    }
    let minutes = elapsed_seconds / 60.0;
    (total_typed as f64 / 5.0) / minutes
}

/// Computes consistency percentage from per-second WPM samples.
///
/// Consistency = 100 * (1 - std_dev / mean), where std_dev and mean are
/// calculated from WPM values in each 1-second window during the test.
/// Returns `100.0` when there's insufficient data (fewer than 2 windows)
/// or when mean is zero.
pub fn consistency(keystroke_times: &[std::time::Instant]) -> f64 {
    if keystroke_times.len() < 2 {
        return 100.0;
    }

    // Get the start time (first keystroke) and end time (last keystroke)
    let start = keystroke_times[0];
    let end = keystroke_times[keystroke_times.len() - 1];
    let total_duration = end.duration_since(start).as_secs_f64();

    if total_duration < 1.0 {
        return 100.0;
    }

    // Bin keystrokes into 1-second windows and compute WPM per window
    let num_windows = total_duration.ceil() as usize;
    let mut window_counts = vec![0usize; num_windows];

    for &t in keystroke_times {
        let secs_since_start = t.duration_since(start).as_secs_f64();
        let window_idx = (secs_since_start.floor() as usize).min(num_windows - 1);
        window_counts[window_idx] += 1;
    }

    // Convert counts to WPM per window: (chars / 5) / (1/60) = chars * 12
    let window_wpms: Vec<f64> = window_counts
        .iter()
        .map(|&c| (c as f64 / 5.0) / (1.0 / 60.0)) // chars per second * 12 = WPM
        .collect();

    let mean = window_wpms.iter().sum::<f64>() / window_wpms.len() as f64;
    if mean == 0.0 {
        return 100.0;
    }

    let variance = window_wpms
        .iter()
        .map(|&wpm| (wpm - mean).powi(2))
        .sum::<f64>()
        / window_wpms.len() as f64;
    let std_dev = variance.sqrt();

    let consistency = 100.0 * (1.0 - std_dev / mean);
    consistency.clamp(0.0, 100.0)
}

/// Computes burst WPM: highest 5-second rolling WPM during the test.
///
/// Slides a 5-second window across the keystroke timestamps and computes
/// WPM for each window, returning the maximum.
/// Returns `0.0` when there are fewer than 2 keystrokes.
pub fn burst_wpm(keystroke_times: &[std::time::Instant]) -> f64 {
    if keystroke_times.len() < 2 {
        return 0.0;
    }

    let start = keystroke_times[0];
    let end = keystroke_times[keystroke_times.len() - 1];
    let total_duration = end.duration_since(start).as_secs_f64();

    if total_duration < 5.0 {
        // If total test is less than 5 seconds, use the whole duration
        let total_chars = keystroke_times.len();
        let minutes = total_duration / 60.0;
        return (total_chars as f64 / 5.0) / minutes;
    }

    // Slide a 5-second window with 0.1s step for precision
    let mut max_wpm = 0.0;
    let step = 0.1; // seconds
    let num_steps = ((total_duration - 5.0) / step).ceil() as usize + 1;

    for i in 0..num_steps {
        let window_start_secs = i as f64 * step;
        let window_start = start + std::time::Duration::from_secs_f64(window_start_secs);
        let window_end = window_start + std::time::Duration::from_secs(5);

        // Count keystrokes in this window
        let count = keystroke_times
            .iter()
            .filter(|&&t| t >= window_start && t < window_end)
            .count();

        let wpm = (count as f64 / 5.0) / (5.0 / 60.0); // (chars/5) / (5/60) minutes
        if wpm > max_wpm {
            max_wpm = wpm;
        }
    }

    max_wpm
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    #[test]
    fn raw_wpm_zero_elapsed_guards() {
        assert_eq!(raw_wpm(100, 0.0), 0.0);
        assert_eq!(raw_wpm(0, 0.0), 0.0);
    }

    #[test]
    fn raw_wpm_basic_calculation() {
        // 300 total chars in 1 minute = (300/5)/1 = 60 WPM
        assert!((raw_wpm(300, 60.0) - 60.0).abs() < f64::EPSILON);
    }

    #[test]
    fn consistency_perfect() {
        // Perfectly spaced keystrokes every 100ms for 10 seconds = 60 keystrokes
        let start = Instant::now();
        let times: Vec<Instant> = (0..60)
            .map(|i| start + Duration::from_millis(i * 100))
            .collect();
        let c = consistency(&times);
        // Should be very close to 100%
        assert!(c > 99.0, "consistency should be near 100%, got {}", c);
    }

    #[test]
    fn consistency_variable() {
        // Highly variable: bursts then pauses
        let start = Instant::now();
        let mut times = Vec::new();
        // Burst: 20 chars in 0.5s
        for i in 0..20 {
            times.push(start + Duration::from_millis(i * 25));
        }
        // Pause: 3 seconds
        // Burst: 20 chars in 0.5s
        for i in 0..20 {
            times.push(start + Duration::from_millis(3500 + i * 25));
        }
        let c = consistency(&times);
        // Should be significantly less than 100%
        assert!(
            c < 80.0,
            "consistency should be low for variable typing, got {}",
            c
        );
    }

    #[test]
    fn burst_wpm_basic() {
        // 50 chars in first 5 seconds, then slow
        let start = Instant::now();
        let mut times = Vec::new();
        for i in 0..50 {
            times.push(start + Duration::from_millis(i * 100));
        }
        for i in 0..10 {
            times.push(start + Duration::from_millis(5000 + i * 500));
        }
        let burst = burst_wpm(&times);
        // 50 chars in 5 seconds = (50/5)/(5/60) = 10 * 12 = 120 WPM
        assert!(
            (burst - 120.0).abs() < 5.0,
            "burst_wpm should be ~120, got {}",
            burst
        );
    }

    #[test]
    fn burst_wpm_short_test() {
        // Test shorter than 5 seconds uses total duration
        let start = Instant::now();
        let times: Vec<Instant> = (0..30)
            .map(|i| start + Duration::from_millis(i * 100))
            .collect();
        // 30 chars in 3 seconds = (30/5)/(3/60) = 6 * 20 = 120 WPM
        let burst = burst_wpm(&times);
        assert!(
            (burst - 120.0).abs() < 5.0,
            "burst_wpm should be ~120, got {}",
            burst
        );
    }
}
