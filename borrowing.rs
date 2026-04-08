fn main() {
    // BORROWING - Using references instead of taking ownership

    let s1 = String::from("hello");

    // &s1 creates a reference (borrow) without taking ownership
    let len = calculate_length(&s1);
    println!("Length of '{}' is {}", s1, len); // s1 still valid!

    // Mutable references
    let mut s2 = String::from("hello");
    change(&mut s2);
    println!("Changed string: {}", s2);

    // RULES:
    // 1. You can have multiple immutable references
    let r1 = &s1;
    let r2 = &s1;
    println!("{} and {}", r1, r2);

    // 2. OR one mutable reference (but not both at the same time)
    let mut s3 = String::from("test");
    let r3 = &mut s3;
    // let r4 = &mut s3; // Error! Can't have two mutable refs
    // let r5 = &s3; // Error! Can't have immutable ref with mutable ref
    r3.push_str(" modified");
    println!("{}", r3);
}

fn calculate_length(s: &String) -> usize {
    s.len()
} // s goes out of scope but doesn't drop the data (it doesn't own it)

fn change(s: &mut String) {
    s.push_str(", world");
}
