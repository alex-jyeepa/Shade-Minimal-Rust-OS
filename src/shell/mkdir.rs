use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use crate::shell::Shell;
use crate::filesystem::FileSystem;

pub fn mkdir(_: &Shell, args: Vec<String>) -> Result<(), String> {
    if args.is_empty() {
        return Err(String::from("mkdir requires at least one argument"));
    }
    
    for path in args.iter() {
        let mut path = path.as_str();
        if path.is_empty() {
            return Err(String::from("Invalid directory name"));
        }
        
        let current_dir;
        if path.starts_with('/') {
            path = path.trim_start_matches('/');
            current_dir = FileSystem::get().read().get_root();
        } else {
            current_dir = FileSystem::get().read().get_current();
        }

        let dirs = path.split('/').collect::<Vec<_>>();
        let name = dirs.last().unwrap();
        let mut current = current_dir;
        for dir in dirs.iter().take(dirs.len() - 1) {
            let child = current.read().get_child(dir);
            if let Some(child) = child {
                current = child;
            } else {
                return Err(format!("No such file or directory: {}", dir));
            }
        }
        
        FileSystem::get().write().mkdir(current, name, None)
            .map_err(|e| format!("Failed to create directory '{}': {}", name, e))?;
    }
    Ok(())
}