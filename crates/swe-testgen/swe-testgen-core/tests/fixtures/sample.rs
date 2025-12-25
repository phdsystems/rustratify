// Sample Rust file for integration testing

/// Add two numbers.
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// Subtract b from a.
pub fn subtract(a: i32, b: i32) -> i32 {
    a - b
}

/// Divide a by b, returning None if b is zero.
pub fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

/// Async function to fetch data.
pub async fn fetch_data(url: &str) -> Result<String, Box<dyn std::error::Error>> {
    // Simulated async fetch
    Ok(format!("Data from {}", url))
}

/// A simple calculator struct.
pub struct Calculator {
    value: i32,
}

impl Calculator {
    /// Create a new calculator with initial value.
    pub fn new(initial: i32) -> Self {
        Self { value: initial }
    }

    /// Add n to the current value.
    pub fn add(&mut self, n: i32) {
        self.value += n;
    }

    /// Subtract n from the current value.
    pub fn subtract(&mut self, n: i32) {
        self.value -= n;
    }

    /// Get the current value.
    pub fn get_value(&self) -> i32 {
        self.value
    }

    /// Reset to zero.
    pub fn reset(&mut self) {
        self.value = 0;
    }
}
