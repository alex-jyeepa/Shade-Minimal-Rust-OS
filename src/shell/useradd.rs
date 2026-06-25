use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use crate::shell::Shell;
use crate::filesystem::{Authentication};

pub fn useradd(_: &Shell, args: Vec<String>) -> Result<(), String> {
    if args.len() < 2 {
        return Err(String::from("Usage: useradd <username> <password>"));
    }

    let username = &args[0];
    let password = &args[1];

    Authentication::get().write().add_user(username, password)
        .map_err(|e| format!("Failed to register user {}: {}", username, e))
}