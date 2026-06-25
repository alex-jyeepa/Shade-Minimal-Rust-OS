use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use crate::shell::Shell;
use crate::filesystem::{Authentication};

pub fn su(_: &Shell, args: Vec<String>) -> Result<(), String> {
    if args.len() < 2 {
        return Err(String::from("Usage: su <username> <password>"));
    }

    let username = &args[0];
    let password = &args[1];

    Authentication::get().write().set_active_user(username, password).map_err(|err| {
        return format!("Login failed for user {}: {}", username, err);
    })
}