// const: global scope, always immutable, type annotation required
const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;

fn main() {
    let mut x = 5; // mut allows reassignment
    println!("The value of x is: {x}");
    println!("The value of const is: {THREE_HOURS_IN_SECONDS}");
    x = 6;
    println!("The value of x is: {x}");

    let y = 5; // shadowing: transforms the value, each binding stays immutable

    let y = y + 1;

    {
        let y = y * 2;
        println!("The value of y in the inner scope is: {y}");
    }

    println!("The value of y is: {y}");

    let spaces = "   ";
    let spaces = spaces.len(); // shadowing can change the type: &str -> usize
    println!("The number of spaces: {spaces}");

    // mut cannot change the type, this would not compile: &str vs usize
    // let mut spaces_mut = "   ";
    // spaces_mut = spaces_mut.len();
}
