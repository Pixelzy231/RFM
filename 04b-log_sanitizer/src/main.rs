//! CLI log sanitizer and latency analyzer demonstrating Rust's ownership,
//! zero-copy slicing (`&str`, `&[T]`), in-place mutation (`&mut String`), and move semantics.

use std::io;

const DEFAULT_LOG: &str = "[INFO] user=admin token=sk_live_987654 latency_ms=142";
const TOKEN_PREFIX: &str = "token=";
const REDACTED_TEXT: &str = "[REDACTED]";

fn main() {
    let mut raw_log = read_log_line();

    // Immutable borrow (`&str`) lives only until `level` is last used.
    let level = extract_level(&raw_log);
    println!("Log level: {level}");

    // Exclusive mutable borrow (`&mut String`) mutates the existing heap buffer in-place.
    redact_token(&mut raw_log);
    println!("Sanitized log: {raw_log}");

    // Borrow a sub-slice (`&[u32]`) before moving full ownership of `latencies`.
    let latencies = vec![120, 450, 95, 610, 180];
    let avg_latency = slice_average(&latencies[1..4]);
    let spike_count = consume_and_count_spikes(latencies, 300);

    println!("Window average: {avg_latency}ms | Latency spikes: {spike_count}");
}

/// Reads a single log line from stdin, falling back to `DEFAULT_LOG` on empty input.
fn read_log_line() -> String {
    let mut buffer = String::new();
    io::stdin()
        .read_line(&mut buffer)
        .expect("Failed to read log line from stdin");

    let trimmed = buffer.trim();
    if trimmed.is_empty() {
        String::from(DEFAULT_LOG)
    } else {
        trimmed.to_string()
    }
}

/// Returns a zero-copy `&str` slice of the log level enclosed in `[...]`.
fn extract_level(line: &str) -> &str {
    let Some(start) = line.find('[') else {
        return "UNKNOWN";
    };
    let Some(end) = line[start + 1..].find(']') else {
        return "UNKNOWN";
    };

    &line[start + 1..start + 1 + end]
}

/// Scrubs the value following `token=` in-place with `[REDACTED]`.
fn redact_token(line: &mut String) {
    let Some(token_idx) = line.find(TOKEN_PREFIX) else {
        return;
    };

    let val_start = token_idx + TOKEN_PREFIX.len();
    let val_end = match line[val_start..].find(' ') {
        Some(offset) => val_start + offset,
        None => line.len(),
    };

    line.replace_range(val_start..val_end, REDACTED_TEXT);
}

/// Calculates the integer average of a borrowed latency window without copying.
fn slice_average(window: &[u32]) -> u32 {
    if window.is_empty() {
        return 0;
    }

    let mut sum = 0;
    for &ms in window {
        sum += ms;
    }
    sum / window.len() as u32
}

/// Consumes `samples`, counts readings strictly above `threshold`, and drops the vector.
fn consume_and_count_spikes(samples: Vec<u32>, threshold: u32) -> usize {
    let mut spikes = 0;
    for ms in samples {
        if ms > threshold {
            spikes += 1;
        }
    }
    spikes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_level_and_redacts_middle_token() {
        let mut log = String::from("[WARN] user=alice token=abc123xyz status=200");
        assert_eq!(extract_level(&log), "WARN");

        redact_token(&mut log);
        assert_eq!(log, "[WARN] user=alice token=[REDACTED] status=200");
    }

    #[test]
    fn redacts_token_at_end_of_line() {
        let mut log = String::from("[ERR] token=top_secret");
        redact_token(&mut log);
        assert_eq!(log, "[ERR] token=[REDACTED]");
    }

    #[test]
    fn handles_malformed_or_tokenless_lines_safely() {
        let mut log = String::from("plain text without brackets or secret");
        assert_eq!(extract_level(&log), "UNKNOWN");

        redact_token(&mut log);
        assert_eq!(log, "plain text without brackets or secret");
    }

    #[test]
    fn averages_slice_before_consuming_vec() {
        let latencies = vec![120, 450, 95, 610, 180];
        assert_eq!(slice_average(&latencies[1..4]), 385);
        assert_eq!(consume_and_count_spikes(latencies, 300), 2);
    }
}
