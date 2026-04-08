fn main() {
    // OWNERSHIP - Rust's most unique feature!
    // Each value has an owner, and there can only be one owner at a time

    // Simple types (stored on stack) implement Copy trait
    let a = 5;
    let b = a; // a is copied, both are valid
    println!("a = {}, b = {}", a, b);

    // String (stored on heap) doesn't implement Copy
    let s1 = String::from("hello");
    let s2 = s1; // s1 is MOVED to s2, s1 is no longer valid
    // println!("{}", s1); // This would error! s1 was moved
    println!("s2 = {}", s2);

    // To keep both valid, use clone
    let s3 = String::from("world");
    let s4 = s3.clone();
    println!("s3 = {}, s4 = {}", s3, s4);

    // Functions take ownership
    let s5 = String::from("ownership");
    takes_ownership(s5);
    // println!("{}", s5); // Error! s5 was moved into function

    let x = 10;
    makes_copy(x); // x is copied, still valid
    println!("x = {}", x);
}

fn takes_ownership(s: String) {
    println!("Function got: {}", s);
} // s goes out of scope and is dropped here

fn makes_copy(n: i32) {
    println!("Function got: {}", n);
}
