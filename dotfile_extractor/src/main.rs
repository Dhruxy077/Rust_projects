use core::iter::Iterator;
use std::fs;
use std::io::{self, Error, Read};

fn main() {
    let file_path = "/home/dhruxy-_-/.config/ghostty/config";

    let contents: String = match fs::read_to_string(file_path) {
        Ok(c) => c,
        Err(e) => {
            println!("Error opening the file: {}", e);
            return;
        }
    };
    let mut extracted_value: Vec<&str> = Vec::new();

    for line in contents.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }

        let value = find_value(line);
        if !value.is_empty() {
            extracted_value.push(value);
            // println!("value pushed: {}", value);
        }
    }

    println!("Extracted values: {}", extracted_value.len());

    for (index, val) in extracted_value.iter().enumerate() {
        println!("value{}:{}", index + 1, val);
    }
}

fn find_value(contents: &str) -> &str {
    let bytes = contents.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b'=' {
            return &contents[i + 1..].trim();
        }
    }
    ""
}
