struct UserAccount {
    username: String,
    email: String,
    sign_in_count: u64,
    is_active: bool,
}

impl UserAccount {
    fn new(username: String, email: String) -> UserAccount {
        UserAccount {
            username,
            email,
            sign_in_count: 1,
            is_active: true,
        }
    }

    fn display_profile(&self) {
        println!("--- User Profile ---");
        println!("Username: {}", self.username);
        println!("email: {}", self.email);
        println!("Total sign: {}", self.sign_in_count);
        println!("Active: {}", self.is_active);
    }

    fn increment_login(&mut self) {
        self.sign_in_count += 1;
    }

    fn deactivate(&mut self) {
        self.is_active = false;
    }
}

fn main() {
    let mut my_user = UserAccount::new(String::from("Dhruv"), String::from("dhruvin@gmail.com"));
    my_user.display_profile();
    my_user.increment_login();
    my_user.deactivate();
    my_user.display_profile();
}
