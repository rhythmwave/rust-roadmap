/// Lesson 05: Traits & Generics
///
/// Go: interfaces (implicit satisfaction)
/// Rust: traits (explicit implementation, more powerful)

// === TRAIT DEFINITION (like Go interface) ===
trait Summary {
    // Required method
    fn summarize(&self) -> String;
    
    // Default implementation (Go doesn't have this)
    fn preview(&self) -> String {
        format!("{}...", &self.summarize()[..20.min(self.summarize().len())])
    }
}

// === STRUCTS ===
struct Article {
    title: String,
    content: String,
    author: String,
}

struct Tweet {
    username: String,
    text: String,
}

// === IMPLEMENT TRAIT (explicit, unlike Go's implicit) ===
impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{}: {} — {}", self.title, &self.content[..50.min(self.content.len())], self.author)
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.text)
    }
}

// === GENERICS WITH TRAIT BOUNDS ===
// Like Go generics, but with trait constraints
fn notify(item: &impl Summary) {
    println!("Breaking: {}", item.summarize());
}

// Same thing, more explicit (trait bound syntax)
fn notify_expanded<T: Summary>(item: &T) {
    println!("Breaking: {}", item.summarize());
}

// Multiple trait bounds
fn display_and_summarize<T: Summary + std::fmt::Debug>(item: &T) {
    println!("{:?}: {}", item, item.summarize());
}

// === TRAIT OBJECTS (dynamic dispatch) ===
// Like Go's interface values
fn notify_any(items: &[Box<dyn Summary>]) {
    for item in items {
        println!("  {}", item.summarize());
    }
}

// === DERIVE TRAITS (auto-implement common traits) ===
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: f64,
    y: f64,
}

impl Point {
    fn distance(&self, other: &Point) -> f64 {
        ((self.x - other.x).powi(2) + (self.y - other.y).powi(2)).sqrt()
    }
}

// Implement Display for custom printing
impl std::fmt::Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

// === CLOSURES (like Go's func literals) ===
fn apply_operation<F>(x: i32, y: i32, op: F) -> i32
where
    F: Fn(i32, i32) -> i32,
{
    op(x, y)
}

fn main() {
    let article = Article {
        title: "Rust is Amazing".to_string(),
        content: "Rust provides memory safety without garbage collection...".to_string(),
        author: "Rhythmwave".to_string(),
    };
    
    let tweet = Tweet {
        username: "rhythmwave".to_string(),
        text: "Learning Rust today! 🦀".to_string(),
    };
    
    // Trait methods
    println!("Article: {}", article.summarize());
    println!("Tweet: {}", tweet.summarize());
    println!("Preview: {}", article.preview());
    
    // Generic function
    notify(&article);
    notify(&tweet);
    
    // Trait objects (dynamic dispatch)
    let items: Vec<Box<dyn Summary>> = vec![
        Box::new(article),
        Box::new(tweet),
    ];
    println!("\nAll items:");
    notify_any(&items);
    
    // Derive traits
    let p1 = Point { x: 0.0, y: 0.0 };
    let p2 = Point { x: 3.0, y: 4.0 };
    println!("\nPoint: {}", p1);
    println!("Debug: {:?}", p1);
    println!("Distance: {:.2}", p1.distance(&p2));
    
    // Closures
    let add = |a, b| a + b;
    let mul = |a, b| a * b;
    println!("\n3 + 4 = {}", apply_operation(3, 4, add));
    println!("3 * 4 = {}", apply_operation(3, 4, mul));
    
    // Iterator with closure
    let numbers = vec![1, 2, 3, 4, 5];
    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    println!("Doubled: {:?}", doubled);
    
    // === GO COMPARISON ===
    println!("\n--- Go vs Rust ---");
    println!("Go:   type Summary interface {{ Summarize() string }}");
    println!("Rust: trait Summary {{ fn summarize(&self) -> String; }}");
    println!();
    println!("Go:   implicit interface satisfaction");
    println!("Rust: explicit impl Summary for Type {{ ... }}");
    println!();
    println!("Go:   func notify(s Summary) {{ ... }}");
    println!("Rust: fn notify(s: &impl Summary) {{ ... }}");
    println!("      fn notify<T: Summary>(s: &T) {{ ... }}");
}
