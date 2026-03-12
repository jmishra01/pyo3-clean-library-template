pub fn add_rs(x: f32, y: f32) -> f32 {
    println!("Rust: {} + {} = {}", x, y, x+y);
    x + y
}

pub fn greetings(name: &str) -> String {
    format!("Hello from Rust, {}!", name)
}