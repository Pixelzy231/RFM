fn main() {
    // 1. Array Shorthand & Slicing
    // TODO: Create an array `readings` of 10 `i32` elements, all initialized to `25`.
    // Then shadow `readings` with a mutable array `[18, 22, 25, 30, 35]`.
    // Extract a slice `peak_readings` containing `[25, 30, 35]` using range syntax.

    let readings = [25; 10];
    println!("Initialized {} baseline readings", readings.len());
    let readings = [18, 22, 25, 30, 35];
    let peak_readings = &readings[2..5];

    // 2. Tuple Destructuring & Direct Indexing
    // TODO: Create a tuple `order` holding: ("INV-902", 4, 15.50, true)
    // (invoice_id: &str, quantity: i32, unit_price: f64, is_vip: bool)
    // Print the invoice ID directly using dot-index syntax (`order.0`),
    // then destructure the tuple into `(invoice_id, quantity, unit_price, is_vip)`.

    let order = ("INV-902", 4, 15.50, true);
    println!("Proccesing invoice: {}", order.0);
    let (invoice_id, quantity, unit_price, is_vip) = order;

    // 3. Expression-Based Functions & Type Unification
    // TODO: Call `calculate_total(quantity, unit_price, is_vip)` and store it in `final_total`.
    // Call `system_status(peak_readings[2])` and store it in `status`.
    let final_total = calculate_total(quantity, unit_price, is_vip);
    let status = system_status(peak_readings[2]);

    // 4. Assertions (Your Self-Check)
    assert_eq!(peak_readings, &[25, 30, 35]);
    assert_eq!(final_total, 52.0);
    assert_eq!(status, "CRITICAL");
    println!("Order {invoice_id} processed: ${final_total} | System: {status}");
}

// TODO: Write `calculate_total(qty: i32, price: f64, is_vip: bool) -> f64`
// Rules:
// - Multiply `qty` (cast to `f64` using `qty as f64`) by `price`.
// - If `is_vip` is true, subtract a flat `10.0` discount.
// - Use an `if / else` expression (no `return` keyword, no trailing semicolon).

fn calculate_total(qty: i32, price: f64, is_vip: bool) -> f64 {
    let total = (qty as f64) * price;
    if is_vip { total - 10.0 } else { total }
}

// TODO: Write `system_status(max_temp: i32) -> &'static str`
// Rules:
// - If `max_temp >= 35`, evaluate to `"CRITICAL"`
// - Else if `max_temp >= 25`, evaluate to `"ELEVATED"`
// - Else, evaluate to `"NORMAL"`
fn system_status(max_temp: i32) -> &'static str {
    if max_temp >= 35 {
        "CRITICAL"
    } else if max_temp >= 25 {
        "ELEVATED"
    } else {
        "NORMAL"
    }
}
