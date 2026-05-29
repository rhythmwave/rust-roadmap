/// Lesson 06: Mini-Project — CLI Tool
///
/// Build a simple CLI that counts words, lines, characters
/// Like Go's os.Args + flag package

use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    // Simple arg parsing (no external crate needed for basics)
    if args.len() < 2 {
        eprintln!("Usage: {} <file> [--words] [--lines] [--chars]", args[0]);
        eprintln!("       {} --help", args[0]);
        process::exit(1);
    }
    
    if args[1] == "--help" {
        println!("CLI Word Counter — Rust Learning Project");
        println!();
        println!("USAGE:");
        println!("  {} <file> [OPTIONS]", args[0]);
        println!();
        println!("OPTIONS:");
        println!("  --words    Count words");
        println!("  --lines    Count lines");
        println!("  --chars    Count characters");
        println!("  (no flag)  Show all counts");
        process::exit(0);
    }
    
    let filename = &args[1];
    let flags: Vec<&String> = args[2..].iter().collect();
    let show_all = flags.is_empty();
    
    // Read file (using ? operator pattern)
    let content = match fs::read_to_string(filename) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error reading '{}': {}", filename, e);
            process::exit(1);
        }
    };
    
    // Count
    let lines = content.lines().count();
    let words = content.split_whitespace().count();
    let chars = content.chars().count();
    
    // Output based on flags
    if show_all || flags.contains(&&"--lines".to_string()) {
        println!("Lines: {}", lines);
    }
    if show_all || flags.contains(&&"--words".to_string()) {
        println!("Words: {}", words);
    }
    if show_all || flags.contains(&&"--chars".to_string()) {
        println!("Chars: {}", chars);
    }
    
    // Bonus: top 5 most common words
    if show_all {
        println!("\nTop 5 words:");
        let mut word_counts: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
        for word in content.split_whitespace() {
            let w = word.to_lowercase();
            let count = word_counts.entry(Box::leak(w.into_boxed_str())).or_insert(0);
            *count += 1;
        }
        
        let mut sorted: Vec<(&&str, &u32)> = word_counts.iter().collect();
        sorted.sort_by(|a, b| b.1.cmp(a.1));
        
        for (word, count) in sorted.iter().take(5) {
            println!("  {}: {}", word, count);
        }
    }
}
