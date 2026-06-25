use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use crate::shell::Shell;
use crate::filesystem::Authentication;

pub fn groupdel(_: &Shell, args: Vec<String>) -> Result<(), String> {
    if args.len() != 1 {
        return Err("Usage: groupdel <groupname>".to_string());
    }
    
    let group_name = &args[0];
    
    // Get authentication system
    let auth = Authentication::get();
    let mut auth_write = auth.write();
    
    // Remove the group
    match auth_write.remove_group(group_name) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to remove group: {}", e))
    }
}