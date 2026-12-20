use std::io;
use axiom_math as math;

fn main() {
    println!("Welcome to Axiom-math!!");
    println!("This is a basic test");

    // This is a basic test code to check if the lib works as expected.

    println!("Enter the first number: ");
    let a = take_input();

    println!("Enter opporand: ");
    let operator = take_opporator();

    println!("Enter the second number: ");
    let b = take_input();

    // Performs calcuations based on the inputs
    let result = match operator.as_str() {
        "+" => Ok(math::addition(a, b)),
        "-" => Ok(math::subtraction(a, b)),
        "*" => Ok(math::multiplication(a, b)),
        "/" => math::division(a, b),
        _ => Err(format!("Invalid operator: {}", operator)),
    };

    match result {
        Ok(value) => println!("Result: {}", value),
        Err(error) => println!("Error: {}", error),
    }
}

fn take_input() -> f64 {
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().parse().expect("Please enter a valid number")
}

fn take_opporator() -> String {
    let mut opporator = String::new();
    io::stdin()
        .read_line(&mut opporator)
        .expect("Failed to read operator");

    opporator.trim().to_string()
}