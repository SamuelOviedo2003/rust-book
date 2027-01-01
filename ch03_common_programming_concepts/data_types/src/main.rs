fn main() {
    // Integer Types
    let unsigned: u8 = 254; // u = unsigned, 8 = bit width, range 0..=255
    println!("unsigned number: {unsigned}");

    let signed: i8 = -127; // i = signed, 8 = bit width, range -128..=127
    println!("signed number: {signed}");

    // each method decides what happens when u8 overflows
    let max: u8 = 255;
    println!("wrapping:    {}", max.wrapping_add(1)); // 0 : wraps around to the type minimum
    println!("saturating:  {}", max.saturating_add(1)); // 255 : clamps at the type maximum
    println!("checked:     {:?}", max.checked_add(1)); // None : Some(v) if it fits, None if it overflows
    println!("overflowing: {:?}", max.overflowing_add(1)); // (0, true) : wrapped value + overflow flag

    // Floating-Point Types
    let default_floating = 2.0; // f64 by default

    let sized_floating: f32 = 3.0;
    println!("floating default: {default_floating} sized floating: {sized_floating}");
}
