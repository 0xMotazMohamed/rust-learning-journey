// CXB Parcels: first label

/// Doc comment (`cargo doc`)
fn main() {
    let weight: u32 = 1200; // grams
    // let weight: u32 = "1200"; // ❌ E0308: "..." is text (&str), not u32

    println!("CXB Parcels"); // `!` = macro
    println!("Tracking: CXB-000001");
    // TODO: read from the scale
    println!("Weight: {} g", weight);
}
