use std::io;

fn main() {
    println!("Enter the mathematical expression: ");

    let mut math_expression = String::new();
    io::stdin()
        .read_line(&mut math_expression)
        .expect("Failed to read the input.");

    let trimmed_expression = math_expression.trim();
    let (result, _) = evaluate_addition_substraction(trimmed_expression);
    println!("Result: {}", result);
}

fn extract(expression: &str) -> (i32, &str) {
    let cleaned_expression = expression.trim_start();
if cleaned_expression.starts_with('(') {
        let after_open_parenthesis = &cleaned_expression[1..];
        let (inner_result, leftover_after_math) = evaluate_addition_substraction(after_open_parenthesis);
        let after_close_parenthesis = &leftover_after_math[1..];
        return (inner_result, after_close_parenthesis);
    }
    let mut number = 0;
    let mut bytes = 0;

    for characters in cleaned_expression.chars() {
        if let Some(digit) = characters.to_digit(10) {
            number = number * 10 + (digit as i32);
            bytes += 1;
        } else {
            break;
        }
    }

    let leftover_expression = &cleaned_expression[bytes..];
    (number, leftover_expression)
}

fn evaluate_multiplication_division(expression: &str) -> (i32, &str) {
    let (mut number, mut leftover_expression) = extract(expression);

    loop {
        leftover_expression = leftover_expression.trim_start();
        if leftover_expression.is_empty() || leftover_expression.starts_with(')') {
            break;
        }

        let operator = leftover_expression.chars().next().unwrap();

        if operator != '*' && operator != '/' {
            break;
        }

        let after_operator = leftover_expression[1..].trim_start();
        let (next_number, new_leftover_expression) = extract(after_operator);

        match operator {
            '*' => number *= next_number,
            '/' => number /= next_number,
            _ => unreachable!(),
        }
        leftover_expression = new_leftover_expression;
    }
    (number, leftover_expression)
}

fn evaluate_addition_substraction(expression: &str) -> (i32, &str) {
    let (mut number, mut leftover_expression) = evaluate_multiplication_division(expression);

    loop {
        leftover_expression = leftover_expression.trim_start();
        if leftover_expression.is_empty() || leftover_expression.starts_with(')') {
            break;
        }
        let operator = leftover_expression.chars().next().unwrap();
        if operator != '+' && operator != '-' {
            break;
        }
        let after_operator = leftover_expression[1..].trim_start();
        let (next_number, new_leftover_expression) =
            evaluate_multiplication_division(after_operator);

        match operator {
            '+' => number += next_number,
            '-' => number -= next_number,
            _ => unreachable!(),
        }
        leftover_expression = new_leftover_expression;
    }
    (number, leftover_expression)
}
