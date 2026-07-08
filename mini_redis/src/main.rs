use core::{
    option::Option::{None, Some},
    result::Result::{self, Ok},
};
use std::collections::HashMap;

#[derive(Debug)]
enum DbValue {
    Str(String),
    Int(i32),
    List(Vec<String>),
}

#[derive(Debug)]
enum DbError {
    KeyNotFound(String),
    TypeMismatch(String),
}

struct Database {
    store: HashMap<String, DbValue>,
}

impl Database {
    fn new() -> Database {
        Database {
            store: HashMap::new(),
        }
    }

    fn set(&mut self, key: String, value: DbValue) {
        self.store.insert(key, value);
    }

    fn get(&self, key: &str) -> Result<&DbValue, DbError> {
        match self.store.get(key) {
            Some(value) => Ok(value),
            None => Err(DbError::KeyNotFound(String::from(key))),
        }
    }

    fn push_to_list(&mut self, key: &str, item: String) -> Result<(), DbError> {
        match self.store.get_mut(key) {
            Some(value) => match value {
                DbValue::List(vec) => {
                    vec.push(item);
                    Ok(())
                }
                DbValue::Str(_) | DbValue::Int(_) => Err(DbError::TypeMismatch(String::from(
                    "Cannot push to a String or Int",
                ))),
            },

            None => Err(DbError::KeyNotFound(String::from(key))),
        }
    }
}
fn main() {
    let mut database = Database::new();
    database.set(String::from("dhruvin"), DbValue::Str(String::from("4343")));
    let value = database.get("dhruvin");
    println!("{:?}", &value);
}
