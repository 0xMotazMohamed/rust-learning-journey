// CXB Parcels: front desk

const MAX_WEIGHT_G: u32 = 30_000; // type required, CAPS

fn main() {
    variables();
    numbers();
    decisions();
}

fn variables() {
    let weight = 1200; // type inferred (i32)
    // weight = 1350; // ❌ E0384: immutable by default

    let mut reading = 1200;
    println!("reading: {reading}");
    reading = 1350;
    println!("reading: {reading}");

    let weight = weight + 50; // shadowing: new variable, same name
    println!("weight: {weight}");

    let typed = "1250";
    let typed: u32 = typed.parse().unwrap(); // shadowing can change type
    println!("typed: {typed}, max: {MAX_WEIGHT_G}");

    let fragile: bool = true;
    let icon: char = '📦'; // single quotes, any Unicode
    println!("{fragile} {icon}");

    let parcel = (1200, true); // tuple: mixed types
    let (w, f) = parcel;
    println!("{} {} | {w} {f}", parcel.0, parcel.1);

    let shelf: [u32; 3] = [500, 2300, 800]; // array: same type, fixed size
    println!("{} {}", shelf[0], shelf[2]); // shelf[3] → panic
}

fn numbers() {
    println!("{}", 0.1 + 0.2); // 0.30000000000000004 → no f64 for money

    let price_cents: u32 = 450; // money in cents
    println!("${}.{:02}", price_cents / 100, price_cents % 100); // / drops remainder, % keeps it

    let count: u8 = 255;
    // count + 1 → dev: panic, release: wraps to 0
    println!("{:?}", count.checked_add(1)); // None
    println!("{}", count.saturating_add(1)); // 255
    println!("{}", count.wrapping_add(1)); // 0

    let weight: u32 = 1200;
    let total: u64 = 5_000_000;
    // weight + total // ❌ no mixing types
    println!("{}", weight as u64 + total);

    let big: u32 = 300;
    println!("{}", big as u8); // 44: `as` cuts bits silently
    println!("{:?}", u8::try_from(big)); // Err: safe conversion
}

fn decisions() {
    let weight: u32 = 21_500;

    // `if` needs a bool: `if weight` ❌
    let handling = if weight > 20_000 { "heavy" } else { "standard" }; // if = expression, same type both sides
    println!("{handling}");

    let price_cents = match weight {
        0..=999 => 450,
        1_000..=4_999 => 790,
        5_000..=19_999 => 1_490,
        _ => 2_990, // must cover all values, else E0004 (price: placeholder)
    };
    println!("${}.{:02}", price_cents / 100, price_cents % 100);
}
