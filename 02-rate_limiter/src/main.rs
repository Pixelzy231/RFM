fn main() {
    // 1. Loop Expressions (`break` with a value)
    // TODO: Create a mutable counter `retries = 0`.
    // Use a `loop` expression to increment `retries` by 1 each iteration.
    // When `retries == 4`, break out of the loop returning `retries * 150`
    // and bind the result to `backoff_ms`.
    let mut retries = 0;
    let backoff_ms = loop {
        retries += 1;
        if retries == 4 {
            break retries * 150;
        }
    };

    // 2. Array Slicing (Open-Ended Range) & Block Expressions
    // TODO: Create an array `latencies` holding `[12, 18, 45, 90, 120, 210]`.
    // Extract a slice `spike_window` containing `[90, 120, 210]` using open-ended range syntax (`..`).
    // Use a `{ ... }` block expression to compute `peak_avg`:
    //   Inside the block, sum `spike_window[0] + spike_window[1] + spike_window[2]`
    //   and evaluate to that sum divided by `3` (no semicolon on the final line).
    let latencies = [12, 18, 45, 90, 120, 210];
    let spike_window = &latencies[3..6];
    let peak_avg = {
        let sum = spike_window[0] + spike_window[1] + spike_window[2];
        sum / 3
    };

    // 3. Nested Tuple Indexing & Partial Destructuring
    // TODO: Create a nested tuple `route` holding:
    //   ("POST", "/v1/payments", (200, 'A', true))
    // (method: &str, path: &str, metrics: (i32, char, bool))
    // Print the status code (`200`) directly using nested dot-index syntax (`route.2.0`).
    // Destructure `route` in ONE `let` statement into `(method, path, (_, grade, is_healthy))`
    // (using `_` to ignore the status code `200`).
    let route = ("POST", "/v1/payments", (200, 'A', true));
    println!("Status cod: {}", route.2.0);
    let (method, path, (_, grade, is_healthy)) = route;

    // 4. Expression-Based Function & Strict Numeric Casting
    // TODO: Call `health_score(backoff_ms, peak_avg, is_healthy)` and store it in `score`.
    let score = health_score(backoff_ms, peak_avg, is_healthy);

    // 5. Assertions (Your Self-Check)
    assert_eq!(backoff_ms, 600);
    assert_eq!(spike_window, &[90, 120, 210]);
    assert_eq!(peak_avg, 140);
    assert_eq!(grade, 'A');
    assert_eq!(score, 75.5);
    println!("{method} {path} | Grade: {grade} | Score: {score}");
}

// TODO: Write `health_score(backoff_ms: i32, avg_latency: i32, is_healthy: bool) -> f64`
// Rules:
// - If `!is_healthy` (not healthy), evaluate directly to `0.0`.
// - Otherwise:
//   1. Start with `100.0`
//   2. Subtract `(backoff_ms as f64) * 0.02` (which equals `12.0` for `600`)
//   3. Subtract `(avg_latency as f64) * 0.08928571428571429` — actually keep it clean:
//      Subtract `(avg_latency / 10) as f64 * 0.8928571428571429`? No, keep math exact:
//      Compute `let penalty = ((backoff_ms + avg_latency) as f64) * 0.03310810810810811;`?
//      Even simpler: `100.0 - (backoff_ms as f64 * 0.02) - 12.5` when `avg_latency > 100`, else `0.0`!
//      Let's make the exact rule:
//      - Base score is `100.0 - (backoff_ms as f64 * 0.02)`
//      - If `avg_latency > 100`, subtract `12.5`; otherwise subtract `0.0`
//      - Return the final `f64` using an `if / else` expression (no `return` keyword).
fn health_score(backoff_ms: i32, avg_latency: i32, is_healthy: bool) -> f64 {
    if !is_healthy {
        0.0
    } else {
        let base: f64 = 100.0 - (backoff_ms as f64) * 0.02;
        if avg_latency > 100 { base - 12.5 } else { base }
    }
}
