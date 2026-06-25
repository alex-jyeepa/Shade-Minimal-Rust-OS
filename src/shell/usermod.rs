use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use crate::shell::Shell;
use crate::filesystem::Authentication;

pub fn usermod(_: &Shell, args: Vec<String>) -> Result<(), String> {
    if args.len() != 3 || (args[0] != "-a" && args[0] != "-r") {
        return Err("Usage: usermod -a|-r <username> <groupname>".to_string());
    }
    
    let action = &args[0];
    let username = &args[1];
    let group_name = &args[2];
    
    // Get authentication system
    let auth = Authentication::get();
    let mut auth_write = auth.write();
    
    match action.as_str() {
        "-a" => {
            // Add user to group
            match auth_write.add_user_to_group(username, group_name) {
                Ok(_) => Ok(()),
                Err(e) => Err(format!("Failed to add user to group: {}", e))
            }
        },
        "-r" => {
            // Remove user from group
            match auth_write.remove_user_from_group(username, group_name) {
                Ok(_) => Ok(()),
                Err(e) => Err(format!("Failed to remove user from group: {}", e))
            }
        },
        _ => Err(format!("Invalid action: {}. Use -a to add or -r to remove", action))
    }
}