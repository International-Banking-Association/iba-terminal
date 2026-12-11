use std::{io::{self, Write}, process::exit};

fn prompt_input(prompt: &str) -> String {
    print!("{}: ", prompt);
    io::stdout().flush().expect("Failed to flush stdout");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let input = input.trim();
    return input.to_string();
}

fn main() {
    let version: &str = env!("CARGO_PKG_VERSION");
    let main_url: &str = "https://iba.puppet57.xyz/php/";
    let login_url: &str = &format!("{}login.php", main_url);

    let username = prompt_input("Username");
    let password = prompt_input("Password");

    let login_response = ureq::post(login_url)
        .send_form([
            ("user", username.clone()),
            ("pass", password.clone()),
            ("ver", version.to_string())
        ])
        .unwrap()
        .into_body()
        .read_to_string()
        .unwrap();
    println!("{}", login_response);

    if login_response == "Account doesn't exist!" {
        println!("Go to IBA support to have them make you an account!");
    } else if login_response != "Logged in!" {
        exit(1);
    } else {
        println!("Banking terminal coming soon!");
    }
}