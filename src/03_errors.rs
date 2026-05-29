/// Lesson 03: Error Handling
///
/// Go: if err != nil { return err }
/// Rust: Result<T, E> + ? operator (same pattern, compiler-enforced)

use std::fs;
use std::io;
use std::num::ParseIntError;

// === CUSTOM ERROR TYPE ===
#[derive(Debug)]
enum AppError {
    Io(io::Error),
    Parse(ParseIntError),
    Custom(String),
}

// Implement From for automatic conversion with ?
impl From<io::Error> for AppError {
    fn from(e: io::Error) -> Self {
        AppError::Io(e)
    }
}

impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self {
        AppError::Parse(e)
    }
}

// === RESULT<T, E> BASICS ===
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

// === THE ? OPERATOR (replaces if err != nil) ===
fn read_number_from_file(path: &str) -> Result<i32, AppError> {
    let content = fs::read_to_string(path)?; // ? propagates error
    let number: i32 = content.trim().parse()?; // ? propagates parse error
    Ok(number)
}

// === CHAINING WITH ? ===
fn process_config(path: &str) -> Result<String, AppError> {
    let content = fs::read_to_string(path)?;
    let port: u32 = content.trim().parse()?;
    Ok(format!("Server on port {}", port))
}

fn main() {
    // Basic Result handling
    match divide(10.0, 3.0) {
        Ok(result) => println!("10 / 3 = {:.2}", result),
        Err(e) => println!("Error: {}", e),
    }
    
    match divide(10.0, 0.0) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
    
    // ? operator in action
    match read_number_from_file("number.txt") {
        Ok(n) => println!("Number: {}", n),
        Err(e) => println!("Error: {:?}", e),
    }
    
    // unwrap_or (default value on error)
    let result = divide(10.0, 0.0).unwrap_or(0.0);
    println!("With default: {}", result);
    
    // map (transform success value)
    let doubled = divide(10.0, 3.0).map(|x| x * 2.0);
    println!("Doubled: {:?}", doubled);
    
    // and_then (chain operations)
    let final_result = divide(10.0, 2.0)
        .and_then(|x| divide(x, 3.0));
    println!("Chained: {:?}", final_result);
    
    // === GO COMPARISON ===
    println!("\n--- Go vs Rust ---");
    println!("Go:   result, err := doThing()");
    println!("      if err != nil {{ return err }}");
    println!("Rust: let result = doThing()?;  // ? does the same thing");
    println!();
    println!("Go:   errors are values (interface {{ Error() string }})");
    println!("Rust: Result<T, E> is a type (compiler enforces handling)");
    println!();
    println!("Go:   nil for missing values");
    println!("Rust: Option<T> = None | Some(T)");
}
