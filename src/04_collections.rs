/// Lesson 04: Collections & Iterators
///
/// Go: []slice, map[K]V
/// Rust: Vec<T>, HashMap<K,V>, Iterator trait

use std::collections::HashMap;

fn main() {
    // === VEC<T> (like Go slices) ===
    println!("--- Vec<T> ---");
    
    let mut scores = vec![85, 92, 78, 95, 88];
    println!("Scores: {:?}", scores);
    
    scores.push(100);
    println!("After push: {:?}", scores);
    
    // Iteration (like Go's range)
    for score in &scores {
        println!("  Score: {}", score);
    }
    
    // Iterator methods (like Go's functional options, but chained)
    let high_scores: Vec<&i32> = scores.iter()
        .filter(|&&s| s > 80)
        .collect();
    println!("High scores: {:?}", high_scores);
    
    // map + collect (like Go's slices.Map)
    let curved: Vec<i32> = scores.iter()
        .map(|s| s + 5)
        .collect();
    println!("Curved: {:?}", curved);
    
    // sum, min, max
    let total: i32 = scores.iter().sum();
    let max = scores.iter().max().unwrap_or(&0);
    println!("Total: {}, Max: {}", total, max);
    
    // === HASHMAP<K,V> (like Go maps) ===
    println!("\n--- HashMap<K,V> ---");
    
    let mut users: HashMap<&str, u32> = HashMap::new();
    users.insert("alice", 30);
    users.insert("bob", 25);
    users.insert("charlie", 35);
    
    // Access with get (returns Option<&V>)
    match users.get("alice") {
        Some(age) => println!("Alice is {}", age),
        None => println!("Not found"),
    }
    
    // Entry API (insert if not exists)
    users.entry("dave").or_insert(28);
    
    // Iterate
    for (name, age) in &users {
        println!("  {} is {}", name, age);
    }
    
    // Count words (classic example)
    let text = "hello world hello rust hello world";
    let mut word_count: HashMap<&str, u32> = HashMap::new();
    for word in text.split_whitespace() {
        let count = word_count.entry(word).or_insert(0);
        *count += 1;
    }
    println!("Word count: {:?}", word_count);
    
    // === STRING OPERATIONS ===
    println!("\n--- Strings ---");
    
    // String vs &str (like Go's string vs []byte)
    let owned: String = String::from("hello"); // heap-allocated
    let borrowed: &str = "hello"; // string literal (static)
    
    // Concatenation
    let mut greeting = String::from("Hello, ");
    greeting.push_str("world!");
    println!("{}", greeting);
    
    // format! macro (like Go's fmt.Sprintf)
    let name = "Rhythmwave";
    let age = 30;
    let msg = format!("{} is {} years old", name, age);
    println!("{}", msg);
    
    // Splitting
    let csv = "apple,banana,cherry";
    let fruits: Vec<&str> = csv.split(',').collect();
    println!("Fruits: {:?}", fruits);
    
    // === TUPLES (anonymous structs) ===
    println!("\n--- Tuples ---");
    
    let point = (10, 20, 30);
    println!("x={}, y={}, z={}", point.0, point.1, point.2);
    
    // Destructuring
    let (x, y, z) = point;
    println!("Destructured: x={}, y={}, z={}", x, y, z);
    
    // Function returning multiple values (like Go)
    let (min, max) = min_max(&scores);
    println!("Min: {}, Max: {}", min, max);
}

fn min_max(scores: &[i32]) -> (i32, i32) {
    let min = *scores.iter().min().unwrap_or(&0);
    let max = *scores.iter().max().unwrap_or(&0);
    (min, max)
}
