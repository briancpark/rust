fn main() {
    // Variables are immutable by default in Rust
    let x = 5;
    println!("x = {}", x);

    // x = 6; // This would cause a compiler error!

    // Use 'mut' to make a variable mutable
    let mut y = 10;
    println!("y = {}", y);
    y = 15;
    println!("y is now = {}", y);

    // Type annotations (Rust usually infers types)
    let z: i32 = 100;
    let pi: f64 = 3.14159;
    let is_rust_fun: bool = true;
    let letter: char = 'A';

    println!("Integer: {}, Float: {}, Bool: {}, Char: {}", z, pi, is_rust_fun, letter);

    // Shadowing - redefining a variable
    let space = "   ";
    let space = space.len(); // Different type, same name!
    println!("Length: {}", space);
}
