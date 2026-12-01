fn main() {
    let mut raw_log = String::from("  ERR_504:upstream_timeout  ");
    normalize_log(&mut raw_log);

    let err_code = extract_code(&raw_log);
    println!("Full log: {raw_log} | Extracted code: {err_code}");

    let byte_sizes = vec![512, 1024, 2048, 4096];
    let avg_large = average_payload(&byte_sizes[1..]);
    let total_bytes = consume_and_total(byte_sizes);

    println!("Sanitized OK | Avg large payload: {avg_large}B | Total: {total_bytes}B");
}

/// Trims surrounding whitespace and converts a log entry to uppercase in-place
/// via mutable reference, avoiding ownership transfer.
fn normalize_log(entry: &mut String) {
    *entry = entry.trim().to_uppercase();
}

/// Returns a zero-copy string slice pointing to the error code prefix before `:`.
fn extract_code(entry: &str) -> &str {
    &entry[0..7]
}

/// Borrows a slice of payload sizes and computes their integer mean without
/// taking ownership of the underlying vector.
fn average_payload(sizes: &[i32]) -> i32 {
    let mut sum = 0;
    for size in sizes {
        sum += *size;
    }
    sum / (sizes.len() as i32)
}

/// Takes full ownership of the payload buffer, totals its elements, and drops
/// the heap allocation upon completion.
fn consume_and_total(buffer: Vec<i32>) -> i32 {
    let mut total = 0;
    for size in buffer {
        total += size;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_slices_without_moving() {
        let mut log = String::from("  ERR_504:upstream_timeout  ");
        normalize_log(&mut log);

        let code = extract_code(&log);
        assert_eq!(log, "ERR_504:UPSTREAM_TIMEOUT");
        assert_eq!(code, "ERR_504");
    }

    #[test]
    fn borrows_slice_before_consuming_buffer() {
        let sizes = vec![512, 1024, 2048, 4096];

        assert_eq!(average_payload(&sizes[1..]), 2389);
        assert_eq!(consume_and_total(sizes), 7680);
    }
}
