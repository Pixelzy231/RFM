fn main() {
    // TODO 1: Create a mutable heap-allocated `String` named `frame` initialized to:
    //   String::from("SENSOR_09|24.5,25.1,89.4,26.0|OK")

    let mut frame = String::from("SENSOR_09|24.5,25.1,89.4,26.0|OK");

    // TODO 2: Borrow `frame` immutably to get the sensor ID via `extract_sensor_id`,
    //   print it, and make sure its borrow ends before mutating `frame` next!
    let sensor_id = extract_sensor_id(&frame);
    println!("Sensor ID: {sensor_id}");

    // TODO 3: Mutably borrow `frame` and pass it to `flag_overheat` so `"OK"` is
    //   replaced with `"ALERT"` in-place. Print the updated `frame`.

    flag_overheat(&mut frame);
    println!("Updated frame: {frame}");

    // TODO 4: Create `voltages` holding `vec![3300, 3290, 2850, 3310, 2790]`.
    //   First, borrow a slice of the LAST 3 elements (`&voltages[2..]`) and pass it
    //   to `window_min` to find the lowest recent voltage.
    //   Next, move ownership of `voltages` into `drain_faults` with a threshold of `3000`.
    //   Print both results.
    let voltages = vec![3300, 3290, 2850, 3310, 2790];
    let min_voltage = window_min(&voltages[2..]);
    let fault_count = drain_faults(voltages, 3000);
    println!("Lowest recent voltage: {min_voltage}mV | Low-voltage faults: {fault_count}");
}

/// Returns a zero-copy `&str` slice of everything before the first `'|'` (`"SENSOR_09"`).
/// Hint: `frame.find('|')` returns `Option<usize>`; use `.unwrap()` for now.
fn extract_sensor_id(frame: &str) -> &str {
    let pipe_idx = frame.find('|').unwrap();
    &frame[..pipe_idx]
}

/// Mutates `frame` in-place so everything after the last `'|'` becomes `"ALERT"`.
/// Hint: `frame.rfind('|')` finds the index of the LAST `'|'`, and
/// `frame.replace_range(idx + 1.., "ALERT")` swaps the tail without reallocating a new String.
fn flag_overheat(frame: &mut String) {
    let idx = frame.rfind('|').unwrap();
    frame.replace_range(idx + 1.., "ALERT");
}

/// Borrows a slice of voltage readings and returns the minimum value in the slice.
/// Hint: Start `let mut min = readings[0];` and loop over `&readings[1..]` (or all of `readings`).
fn window_min(readings: &[i32]) -> i32 {
    let mut min = readings[0];

    for &voltage in readings {
        if voltage < min {
            min = voltage;
        }
    }
    min
}

/// Takes full ownership of `buffer`, counts how many readings are strictly less than
/// `min_safe` (`< min_safe`), returns that count, and drops `buffer` automatically.
fn drain_faults(buffer: Vec<i32>, min_safe: i32) -> usize {
    let mut count: usize = 0;
    for voltage in buffer {
        if voltage < min_safe {
            count += 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slices_and_flags_in_place() {
        let mut frame = String::from("SENSOR_09|24.5,25.1,89.4,26.0|OK");
        assert_eq!(extract_sensor_id(&frame), "SENSOR_09");

        flag_overheat(&mut frame);
        assert_eq!(frame, "SENSOR_09|24.5,25.1,89.4,26.0|ALERT");
    }

    #[test]
    fn borrows_window_before_draining() {
        let voltages = vec![3300, 3290, 2850, 3310, 2790];
        assert_eq!(window_min(&voltages[2..]), 2790);
        assert_eq!(drain_faults(voltages, 3000), 2);
    }
}
