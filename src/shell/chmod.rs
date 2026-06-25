use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use crate::filesystem::FileSystem;
use crate::filesystem::Permissions;
use crate::shell::Shell;
use crate::println;

pub fn chmod(_: &Shell, args: Vec<String>) -> Result<(), String> {
    if args.len() != 2 {
        return Err("Usage: chmod <permissions> <file>".to_string());
    }

    let mut path = args[1].as_str();
    let current_dir;
    if path.starts_with('/') {
        path = path.trim_start_matches('/');
        current_dir = FileSystem::get().read().get_root();
    } else {
        current_dir = FileSystem::get().read().get_current();
    }
    
    let dirs = path.split('/').collect::<Vec<_>>();
    let mut current = current_dir;
    for dir in dirs.iter() {
        let child = current.read().get_child(dir);
        if let Some(child) = child {
            current = child;
        } else {
            return Err(format!("No such file or directory: {}", dir));
        }
    }

    let file = current;
    let permissions_str = args[0].as_str();

    let mut chars = permissions_str.chars();
    
    let owner = chars.next().unwrap().to_digit(8).unwrap() as u8;
    let group = chars.next().unwrap().to_digit(8).unwrap() as u8;
    let other = chars.next().unwrap().to_digit(8).unwrap() as u8;

    if owner > 7 || group > 7 || other > 7 {
        println!("Invalid permissions: {}", permissions_str);
        return Err(format!("Invalid permissions: {}", permissions_str));
    }

    FileSystem::get().write().chmod(file, Permissions {owner, group, other})
        .map_err(|e| format!("Failed to change permissions: {}", e))?;
    Ok(())
}