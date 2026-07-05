use core::result::Result::Err;
use std::io;

fn main() {
    println!("Please give the input:");
    let mut input_temperature = String::new();
    io::stdin()
        .read_line(&mut input_temperature)
        .expect("failed to read the line");
    let mut temperature: i32 = match input_temperature.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid input. Please enter a valid i32 number");
            return;
        }
    };

    for _ in 1..6 {
        let is_hot: bool = analyze_temperature(temperature);
        if is_hot {
            println!("CRITICAL: System too hot! ({})", temperature);
            break;
        } else {
            println!("system cold/normal. Temp:{}", temperature);
        }
        temperature += 1;
    }
}

fn analyze_temperature(temperature: i32) -> bool {
    temperature >= 80
}
