use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use crate::filesystem::FileSystem;
use crate::shell::Shell;

pub fn chown(_: &Shell, args: Vec<String>) -> Result<(), String> {
    if args.len() != 2 {
        return Err("Usage: chown <user> <file> or chown :<group> <file>".to_string());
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
    for dir in dirs.iter(){
        let child = current.read().get_child(dir);
        if let Some(child) = child {
            current = child;
        } else {
            return Err(format!("No such file or directory: {}", dir));
        }
    }

    let file = current;
    let user_or_group = args[0].as_str();
    let mut user = None;
    let mut group = None;
    
    if user_or_group.starts_with(':') {
        group = Some(user_or_group.trim_start_matches(':'));
    } else {
        user = Some(user_or_group);
    }
    
    FileSystem::get().write().chown(file, user, group)
        .map_err(|e| format!("Failed to change ownership: {}", e))?;
    
    Ok(())
}