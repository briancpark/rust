// Structs - custom data types
struct User {
    username: String,
    email: String,
    active: bool,
    sign_in_count: u64,
}

// Struct with methods
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // Method (takes &self)
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // Associated function (like static method, no self)
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

// Enums - types that can be one of several variants
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

fn main() {
    // Creating a struct
    let user1 = User {
        email: String::from("user@example.com"),
        username: String::from("rustacean"),
        active: true,
        sign_in_count: 1,
    };

    println!("User: {}, Email: {}", user1.username, user1.email);

    // Using methods
    let rect = Rectangle {
        width: 30,
        height: 50,
    };
    println!("Rectangle area: {}", rect.area());

    let sq = Rectangle::square(20);
    println!("Square area: {}", sq.area());

    // Using enums
    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));

    // Pattern matching with enums
    let msg = Message::Write(String::from("hello"));
    process_message(msg);
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Quit message"),
        Message::Move { x, y } => println!("Move to x: {}, y: {}", x, y),
        Message::Write(text) => println!("Text: {}", text),
        Message::ChangeColor(r, g, b) => println!("Color: ({}, {}, {})", r, g, b),
    }
}
