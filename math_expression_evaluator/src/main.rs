use std::io;

fn main() {
    println!("Enter the mathematical expression:\n");

    let mut math_exp = String::new();

    io::stdin()
        .read_line(&mut math_exp)
        .expect("Failed to read the line.");
    let trimmed_exp = math_exp.trim();
    let (final_answer, _) = evaluate_add_sub(trimmed_exp);
    println!("Result: {}", final_answer);
}

fn extract(expr: &str) -> (i32, &str) {
    let clean_expr = expr.trim_start();

    if clean_expr.starts_with('(') {
        let after_open_parenthesis = &clean_expr[1..];
        let (inner_result, leftover_after_math) = evaluate_add_sub(after_open_parenthesis);
        let after_close_parenthesis = &leftover_after_math[1..];
        return (inner_result, after_close_parenthesis);
    }
    let mut num = 0;
    let mut bytes_read = 0;

    for character in clean_expr.chars() {
        if let Some(digit) = character.to_digit(10) {
            num = num * 10 + (digit as i32);
            bytes_read += 1;
        } else {
            break;
        }
    }

    let leftover_string = &clean_expr[bytes_read..];
    (num, leftover_string)
}
fn evaluate_mul_div(expr: &str) -> (i32, &str) {
    let (mut result, mut leftover) = extract(expr);

    loop {
        leftover = leftover.trim_start();
        if leftover.is_empty() || leftover.starts_with(')') {
            break;
        }

        let operator = leftover.chars().next().unwrap();

        if operator != '*' && operator != '/' {
            break;
        }

        let after_operator = leftover[1..].trim_start();

        let (next_number, new_leftover) = extract(after_operator);

        match operator {
            '*' => result *= next_number,
            '/' => result /= next_number,
            _ => unreachable!(),
        }
        leftover = new_leftover;
    }

    (result, leftover)
}

fn evaluate_add_sub(expr: &str) -> (i32, &str) {
    let (mut result, mut leftover) = evaluate_mul_div(expr);

    loop {
        leftover = leftover.trim_start();
        if leftover.is_empty() || leftover.starts_with(')') {
            break;
        }

        let operator = leftover.chars().next().unwrap();

        if operator != '+' && operator != '-' {
            break;
        }

        let after_operator = leftover[1..].trim_start();

        let (next_number, new_leftover) = evaluate_mul_div(after_operator);

        match operator {
            '+' => result += next_number,
            '-' => result -= next_number,
            _ => unreachable!(),
        }
        leftover = new_leftover;
    }

    (result, leftover)
}
