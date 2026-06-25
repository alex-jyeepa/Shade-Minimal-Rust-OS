use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use crate::shell::Shell;
use crate::filesystem::{Authentication};

pub fn groupadd(_: &Shell, args: Vec<String>) -> Result<(), String> {
    if args.len() != 1 {
        return Err(format!("Usage: groupadd <groupname>"));
    }
    
    let group_name = &args[0];
    
    // Get authentication system
    let auth = Authentication::get();
    let mut auth_write = auth.write();
    
    // Add the new group
    match auth_write.add_group(group_name) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("Failed to add group: {}", e))
    }
}