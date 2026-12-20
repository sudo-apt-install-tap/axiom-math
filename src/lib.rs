// This is a rust library that has basic arithmetic operations.

pub fn addition(a: f64, b: f64) -> f64 {
    a + b
}

// why did we use f64 instead of i32?
// This engine is designed to help us compute complex scientific calculations, f64 allows us to have floating point intergers, this is more sutable for scientific calculations. i32 is interger based and has limited range although it is less complex to compute.

pub fn subtraction(a: f64, b: f64) -> f64 {
    a - b
}

// similarly, we use f64 for subtraction.

pub fn multiplication(a: f64, b: f64) -> f64 {
    a * b
}

pub fn division(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        return Err(String::from("Math error: Division by zero is not allowed."));
    }
    Ok(a / b)
}