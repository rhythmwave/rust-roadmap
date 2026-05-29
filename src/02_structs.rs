/// Lesson 02: Structs & Methods
///
/// Go: struct + methods attached via receiver
/// Rust: struct + impl blocks

// === BASIC STRUCT ===
struct User {
    username: String,
    email: String,
    age: u32,
    active: bool,
}

// Methods via impl block (like Go's type methods)
impl User {
    // Associated function (like Go's constructor pattern)
    // Called as User::new(...), not user.new(...)
    fn new(username: &str, email: &str, age: u32) -> Self {
        Self {
            username: username.to_string(),
            email: email.to_string(),
            age,
            active: true,
        }
    }

    // Method with &self (read-only, like Go's (u User))
    fn summary(&self) -> String {
        format!("{} ({})", self.username, self.email)
    }

    // Method with &mut self (can modify, like Go's (u *User))
    fn deactivate(&mut self) {
        self.active = false;
    }
}

// === ENUMS (much more powerful than Go's iota) ===
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

impl IpAddr {
    fn display(&self) -> String {
        match self {
            IpAddr::V4(a, b, c, d) => format!("{}.{}.{}.{}", a, b, c, d),
            IpAddr::V6(addr) => addr.clone(),
        }
    }
}

// === OPTION<T> (replaces nil/null) ===
fn find_user(id: u32) -> Option<User> {
    if id == 1 {
        Some(User::new("rhythmwave", "rw@example.com", 30))
    } else {
        None // No null in Rust!
    }
}

fn main() {
    // Creating instances
    let mut user = User::new("rhythmwave", "rw@bayudn.pro", 30);
    println!("User: {}", user.summary());
    
    user.deactivate();
    println!("Active: {}", user.active);
    
    // Struct update syntax (like Go's spread)
    let user2 = User {
        email: "new@example.com".to_string(),
        ..user // fill remaining from user (moves username!)
    };
    // println!("{}", user.username); // ❌ moved
    println!("User2: {}", user2.summary());
    
    // Enums + match (like Go's type switch, but exhaustive)
    let addr = IpAddr::V4(127, 0, 0, 1);
    println!("IP: {}", addr.display());
    
    // Option handling
    match find_user(1) {
        Some(u) => println!("Found: {}", u.summary()),
        None => println!("Not found"),
    }
    
    // ? operator equivalent: .unwrap_or(), .map(), .and_then()
    let name = find_user(99)
        .map(|u| u.username)
        .unwrap_or(String::from("anonymous"));
    println!("Name: {}", name);
    
    // === GO COMPARISON ===
    println!("\n--- Go vs Rust ---");
    println!("Go:   type User struct {{ ... }}");
    println!("Rust: struct User {{ ... }}");
    println!();
    println!("Go:   func (u *User) Method() {{ ... }}");
    println!("Rust: impl User {{ fn method(&self) {{ ... }} }}");
    println!();
    println!("Go:   var user *User = nil  (null pointer)");
    println!("Rust: Option<User> = None   (no null, compiler-enforced)");
}
