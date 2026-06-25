use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use crate::filesystem::{FileSystem};
use crate::shell::Shell;

pub fn cd(_: &Shell, args: Vec<String>) -> Result<(), String> {
    if args.len() != 1 {
        Err("Usage: cd <path>".to_string())
    } else { 
        let mut path = args[0].as_str();
        let mut starting_dir;
        if path.starts_with("/") {
            path = path.trim_start_matches("/");
            starting_dir = FileSystem::get().read().get_root();
        } else {
            starting_dir = FileSystem::get().read().get_current();
        }
        let dirs = path.split('/').collect::<Vec<_>>();
        for dir in dirs {
            let new_dir = FileSystem::change_directory(starting_dir, dir);
            match new_dir { 
                Ok(new_dir) => starting_dir = new_dir,
                Err(e) => return Err(format!("Failed to change directory to {}: {}", dir, e))
            }
        }
        
        FileSystem::get().write().set_current(starting_dir);
        Ok(())
    }
}