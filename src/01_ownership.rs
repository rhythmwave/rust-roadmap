/// Lesson 01: Ownership & Borrowing
///
/// KEY CONCEPT: Every value has exactly ONE owner.
/// When the owner goes out of scope, the value is dropped (freed).
/// No garbage collector. No manual free. The compiler handles it.

fn main() {
    // === MOVE SEMANTICS (like Go's slices, but enforced) ===
    println!("--- Move Semantics ---");
    
    let s1 = String::from("hello");
    let s2 = s1; // s1 is MOVED into s2. s1 is no longer valid.
    
    // println!("{}", s1); // ❌ COMPILE ERROR: value borrowed after move
    println!("s2 = {}", s2); // ✅ Only s2 owns the data now
    
    // To "copy" explicitly:
    let s3 = s2.clone();
    println!("s2 = {}, s3 = {}", s2, s3); // ✅ Both valid (deep copy)
    
    // === OWNERSHIP & FUNCTIONS ===
    println!("\n--- Ownership Transfer ---");
    
    let name = String::from("Rhythmwave");
    greet(name); // name is MOVED into the function
    // println!("{}", name); // ❌ COMPILE ERROR: name was moved
    
    // Fix: pass a reference (borrow)
    let name2 = String::from("Rhythmwave");
    greet_ref(&name2); // name2 is BORROWED, not moved
    println!("Still have: {}", name2); // ✅ Works!
    
    // === MUTABLE REFERENCES ===
    println!("\n--- Mutable References ---");
    
    let mut score = 10;
    add_points(&mut score);
    println!("Score: {}", score); // 15
    
    // RULE: Only ONE mutable reference at a time (prevents data races)
    // RULE: Can't have mutable + immutable refs at the same time
    
    // === STRING SLICES (&str) ===
    println!("\n--- String Slices ---");
    
    let s = String::from("hello world");
    let word = first_word(&s);
    println!("First word: {}", word);
    
    // &str is a "borrowed view" into a String — no ownership
    // This is why function args should usually be &str, not String
    
    // === GO COMPARISON ===
    println!("\n--- Go vs Rust ---");
    println!("Go:   x := \"hello\"  → y = x  → both valid (copies header)");
    println!("Rust: let x = String::from(\"hello\");");
    println!("      let y = x;  → x is INVALID (moved)");
    println!("      let y = x.clone();  → both valid (deep copy)");
    println!();
    println!("Go:   func takes string  → always a copy of the header");
    println!("Rust: func takes String  → takes ownership (moved)");
    println!("      func takes &String → borrows (read-only)");
    println!("      func takes &mut String → borrows (read-write)");
}

fn greet(name: String) {
    println!("Hello, {}!", name);
} // name is dropped here

fn greet_ref(name: &String) {
    println!("Hello, {}!", name);
} // name is NOT dropped (we only borrowed it)

fn add_points(score: &mut i32) {
    *score += 5; // * dereferences the pointer
}

fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[..i];
        }
    }
    s
}
