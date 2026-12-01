use std::time::Duration;

use unicode_width::UnicodeWidthChar;

pub(crate) fn wrap_preserving_spaces(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![text.to_string()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut current_width = 0usize;
    for ch in text.chars() {
        if ch == '\n' {
            lines.push(current);
            current = String::new();
            current_width = 0;
            continue;
        }
        if ch == '\t' {
            for _ in 0..4 {
                if current_width == width {
                    lines.push(current);
                    current = String::new();
                    current_width = 0;
                }
                current.push(' ');
                current_width += 1;
            }
            continue;
        }
        let ch_width = UnicodeWidthChar::width(ch).unwrap_or(0);
        if current_width + ch_width > width && !current.is_empty() {
            lines.push(current);
            current = String::new();
            current_width = 0;
        }
        current.push(ch);
        current_width += ch_width;
    }
    lines.push(current);
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// `Timeout in 4:32` — the hour field only appears when there is one, so the
/// footer stays narrow for the common short-budget case.
pub(crate) fn countdown_label(remaining: Duration) -> String {
    // Rounded up, matching the web UI: the clock reads 0:01 through the final
    // second and only reaches 0:00 at the deadline. Truncating would show 0:00
    // for a whole second while the session was still open, and would make
    // `--timeout 4` open on 0:03 as if a second had already been spent.
    let seconds = remaining.as_millis().div_ceil(1_000) as u64;
    let (hours, minutes, seconds) = (seconds / 3600, (seconds % 3600) / 60, seconds % 60);
    if hours > 0 {
        format!("Timeout in {hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("Timeout in {minutes}:{seconds:02}")
    }
}
