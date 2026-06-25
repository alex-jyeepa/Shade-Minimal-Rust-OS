use alloc::string::{String};
use alloc::vec::Vec;
use crate::filesystem::FileSystem;
use crate::println;
use crate::shell::Shell;
use alloc::format;

pub fn ls(_: &Shell, args: Vec<String>) -> Result<(), String> {
    // Parse arguments
    let mut show_detailed = false;
    let mut show_hidden = false;
    
    for arg in &args {
        if arg == "-l" {
            show_detailed = true;
        } else if arg == "-a" {
            show_hidden = true;
        } else if arg == "-la" || arg == "-al" {
            show_detailed = true;
            show_hidden = true;
        }
    }
    
    let fs = FileSystem::get();
    let current_dir = fs.read().get_current();
    
    if !show_detailed {
        // Original simple listing functionality
        let children = current_dir.read()
            .get_children()
            .unwrap()
            .iter()
            .map(|(name, _)| name.clone())
            .filter(|name| show_hidden || !name.starts_with('.'))
            .collect::<Vec<String>>()
            .join(" ");
            
        println!("{}", children);
    } else {
        // Detailed listing with permissions, owner, and group
        if let Some(children) = current_dir.read().get_children() {
            for (name, file_node) in children.iter() {
                if !show_hidden && name.starts_with('.') {
                    continue;
                }
                
                let node = file_node.read();
                let permissions = node.get_permissions();
                let is_dir = node.is_dir();
                
                // Get owner and group with extended lifetimes
                let owner_lock = node.get_owner();
                let owner_read = owner_lock.read();
                let owner = owner_read.get_username();
                println!("Owner: {}", owner);
                
                let group_lock = node.get_group();
                let group_read = group_lock.read();
                let group = group_read.get_name();
                
                let type_char = if is_dir { 'd' } else { '-' };
                let perm_str = format!("{}{}{}{}{}{}{}{}{}{}",
                    type_char,
                    if permissions.owner & 4 > 0 { 'r' } else { '-' },
                    if permissions.owner & 2 > 0 { 'w' } else { '-' },
                    if permissions.owner & 1 > 0 { 'x' } else { '-' },
                    if permissions.group & 4 > 0 { 'r' } else { '-' },
                    if permissions.group & 2 > 0 { 'w' } else { '-' },
                    if permissions.group & 1 > 0 { 'x' } else { '-' },
                    if permissions.other & 4 > 0 { 'r' } else { '-' },
                    if permissions.other & 2 > 0 { 'w' } else { '-' },
                    if permissions.other & 1 > 0 { 'x' } else { '-' }
                );
                
                println!("{} {:8} {:8} {}", perm_str, owner, group, name);
            }
        }
    }
    
    Ok(())
}