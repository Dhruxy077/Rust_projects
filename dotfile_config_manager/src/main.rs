use core::result::Result::Err;
use core::{iter::Iterator, option::Option::Some, result::Result};
use std::collections::HashMap;
use std::fs::File;
use std::io;
use std::io::Read;

#[derive(Debug)]
#[allow(dead_code)]
enum ConfigError {
    MissingEqualsSign(u32),
    EmptyKey(u32),
    EmptyValue(u32),
    FileNotfound(String),
}

fn parse_config(raw_content: &str) -> Result<HashMap<String, Vec<String>>, ConfigError> {
    let mut config_data: HashMap<String, Vec<String>> = HashMap::new();

    for (index, line) in raw_content.lines().enumerate() {
        let line_num = { index + 1 } as u32;
        let trimmed = line.trim();

        if trimmed.is_empty() || trimmed.starts_with("#") {
            continue;
        }

        let eql_index = match trimmed.find('=') {
            Some(idx) => idx,
            None => return Err(ConfigError::MissingEqualsSign(line_num)),
        };

        let key = trimmed[0..eql_index].trim();
        let value = trimmed[eql_index + 1..].trim();

        if key.is_empty() {
            return Err(ConfigError::EmptyKey(line_num));
        }

        if value.is_empty() {
            return Err(ConfigError::EmptyValue(line_num));
        };

        let key_str = String::from(key);
        let value_str = String::from(value);

        // config_data.insert(String::from(key), String::from(value));

        config_data
            .entry(key_str)
            .or_insert_with(Vec::new)
            .push(value_str);
    }

    Ok(config_data)
}

fn main() {
    let config_file_path: String = String::from("/home/dhruxy-_-/.config/hypr/configs/binds.conf");
    let config_file: Result<File, io::Error> = File::open(&config_file_path);
    let mut file: File = match config_file {
        Ok(f) => f,
        Err(e) => {
            print!(
                "Error opening file: {:?}",
                ConfigError::FileNotfound(e.to_string())
            );
            return;
        }
    };

    let mut config_file_contents: String = String::new();
    let _ = file.read_to_string(&mut config_file_contents);

    // Printing the file contents
    // for line in config_file_contents.lines() {
    //     println!("{:#?}", line);
    // }

    let config_file_data: HashMap<String, Vec<String>> = match parse_config(&config_file_contents) {
        Ok(data) => data,
        Err(e) => {
            print!("Error: {:?}", e);
            return;
        }
    };

    println!("Parsed map: {:#?}", config_file_data);
}
