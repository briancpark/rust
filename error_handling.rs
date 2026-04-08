use std::fs::File;
use std::io::ErrorKind;

fn main() {
    // Option<T> - used when a value might be absent
    let some_number = Some(5);
    let no_number: Option<i32> = None;

    match some_number {
        Some(n) => println!("Got number: {}", n),
        None => println!("No number"),
    }

    // Result<T, E> - used for operations that can fail
    let result = divide(10.0, 2.0);
    match result {
        Ok(value) => println!("Result: {}", value),
        Err(e) => println!("Error: {}", e),
    }

    let error_result = divide(10.0, 0.0);
    match error_result {
        Ok(value) => println!("Result: {}", value),
        Err(e) => println!("Error: {}", e),
    }

    // Using if let for cleaner code
    if let Some(n) = some_number {
        println!("Number is {}", n);
    }

    // The ? operator - propagates errors
    // (Can't use in main for this example, but here's the pattern)
    println!("\nTrying to open a file...");
    let file_result = File::open("test.txt");

    let file = match file_result {
        Ok(f) => {
            println!("File opened successfully!");
            f
        },
        Err(error) => match error.kind() {
            ErrorKind::NotFound => {
                println!("File not found - that's okay, this is just a demo!");
                return;
            },
            other_error => {
                println!("Problem opening file: {:?}", other_error);
                return;
            }
        },
    };
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}
