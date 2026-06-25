pub mod authentication;

use alloc::collections::{BTreeMap};
use alloc::string::String;
use alloc::format;
use alloc::sync::Arc;
use alloc::vec::Vec;
use spin::RwLock;
use lazy_static::lazy_static;
pub(crate) use crate::filesystem::authentication::{Authentication, Group, Permissions, User};
use crate::filesystem::authentication::Permission::{Read, Write};

pub enum FileNode {
    Dir {
        name: String,
        parent: Option<Arc<RwLock<FileNode>>>,
        children: BTreeMap<String, Arc<RwLock<FileNode>>>,
        owner_id: u64,
        group_id: u64,
        permissions: Permissions,
    },
    File {
        name: String,
        parent: Option<Arc<RwLock<FileNode>>>,
        owner_id: u64,
        group_id: u64,
        permissions: Permissions,
    },
}

impl FileNode {
    pub fn create_root() -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(FileNode::Dir {
            name: String::from("root"),
            parent: None,
            children: BTreeMap::new(),
            owner_id: 0,
            group_id: 0,
            permissions: Permissions::dir_default(),
        }))
    }
    
    pub fn is_dir(&self) -> bool {
        match self {
            FileNode::Dir { .. } => true,
            FileNode::File { .. } => false,
        }
    }

    pub fn get_name(&self) -> &str {
        match self {
            FileNode::Dir { name, .. } => name,
            FileNode::File { name, .. } => name,
        }
    }
    
    pub fn get_parent(&self) -> Option<Arc<RwLock<FileNode>>> {
        match self {
            FileNode::Dir { parent, .. } => parent.clone(),
            FileNode::File { parent, .. } => parent.clone(),
        }
    }
    
    pub fn get_children(&self) -> Option<&BTreeMap<String, Arc<RwLock<FileNode>>>> {
        match self {
            FileNode::Dir { children, .. } => Some(children),
            FileNode::File { .. } => None,
        }
    }

    fn get_children_mut(&mut self) -> Option<&mut BTreeMap<String, Arc<RwLock<FileNode>>>> {
        match self {
            FileNode::Dir { children, .. } => Some(children),
            FileNode::File { .. } => None,
        }
    }
    
    pub fn get_child(&self, name: &str) -> Option<Arc<RwLock<FileNode>>> {
        match self {
            FileNode::Dir { children, .. } => children.get(name).cloned(),
            FileNode::File { .. } => None,
        }
    }
    
    pub fn add_child(&mut self, name: &str, file: Arc<RwLock<FileNode>>) -> Result<(), &'static str> {
        match self {
            FileNode::Dir { children, .. } => {
                if children.contains_key(name) {
                    return Err("File or directory already exists");
                }
                children.insert(String::from(name), file);
                Ok(())
            },
            FileNode::File { .. } => Err("Cannot add child to a file"),
        }
    }
    
    pub fn path(&self) -> String {
        match self {
            FileNode::Dir { name, parent, .. } | FileNode::File { name, parent, .. } => {
                if name.is_empty() {
                    return String::from("/");
                }

                if let Some(parent) = parent {
                    let parent_path = parent.read().path();
                    if parent_path == "/" {
                        format!("/{}", name)
                    } else {
                        format!("{}/{}", parent_path, name)
                    }
                } else {
                    String::from(name)
                }
            }
        }
    }
    
    pub fn get_owner(&self) -> Arc<RwLock<User>> {
        match self {
            FileNode::Dir { owner_id, .. } => Authentication::get().read().get_user_by_id(*owner_id).unwrap(),
            FileNode::File { owner_id, .. } => Authentication::get().read().get_user_by_id(*owner_id).unwrap(),
        }
    }

    pub fn set_owner(&mut self, owner: Arc<RwLock<User>>) {
        match self {
            FileNode::Dir { owner_id: o, .. } => *o = owner.read().get_id(),
            FileNode::File { owner_id: o, .. } => *o = owner.read().get_id()
        }
    }
    
    pub fn get_group(&self) -> Arc<RwLock<Group>> {
        match self {
            FileNode::Dir { group_id, .. } => Authentication::get().read().get_group_by_id(*group_id).unwrap(),
            FileNode::File { group_id, .. } => Authentication::get().read().get_group_by_id(*group_id).unwrap(),
        }
    }

    pub fn set_group(&mut self, group: Arc<RwLock<Group>>) {
        match self {
            FileNode::Dir { group_id: g, .. } => *g = group.read().get_id(),
            FileNode::File { group_id: g, .. } => *g = group.read().get_id()
        }
    }
    
    pub fn get_permissions(&self) -> Permissions {
        match self {
            FileNode::Dir { permissions, .. } => permissions.clone(),
            FileNode::File { permissions, .. } => permissions.clone(),
        }
    }

    pub fn set_permissions(&mut self, permissions: Permissions) {
        match self {
            FileNode::Dir { permissions: p, .. } => *p = permissions,
            FileNode::File { permissions: p, .. } => *p = permissions,
        }
    }
}

pub struct FileSystem {
    root: Arc<RwLock<FileNode>>,
    current: Arc<RwLock<FileNode>>,
}

// Global FileSystem instance
lazy_static! {
    static ref FILESYSTEM: RwLock<Option<Arc<RwLock<FileSystem>>>> = RwLock::new(None);
}

impl FileSystem {
    pub fn new() -> Self {
        if FILESYSTEM.read().is_some() {
            panic!("FileSystem already initialized");
        }
        let root = FileNode::create_root();
        Self {
            root: root.clone(),
            current: root.clone()
        }
    }

    pub fn init() -> Arc<RwLock<Self>> {
        let fs = Arc::new(RwLock::new(FileSystem::new()));
        FILESYSTEM.write().replace(fs.clone());
        fs
    }

    pub fn get() -> Arc<RwLock<Self>> {
        FILESYSTEM.read().as_ref().unwrap().clone()
    }

    pub fn destroy() {
        FILESYSTEM.write().take();
    }

    pub fn get_root(&self) -> Arc<RwLock<FileNode>> {
        self.root.clone()
    }

    pub fn get_current(&self) -> Arc<RwLock<FileNode>> {
        self.current.clone()
    }

    pub fn set_current(&mut self, file: Arc<RwLock<FileNode>>) {
        self.current = file;
    }

    pub fn change_directory(current: Arc<RwLock<FileNode>>, dir: &str) -> Result<Arc<RwLock<FileNode>>, &'static str> {
        let current = current;

        if !Authentication::get().read().check_access(&current.read(), Read) {
            return Err("Permission denied");
        }

        if dir == "." {
            return Ok(current);
        }
        if dir == ".." {
            let parent = current.read().get_parent();
            return if let Some(parent) = parent {
                Ok(parent)
            } else {
                Ok(current)
            }
        }
        let child = current.read().get_child(dir);
        if let Some(child) = child {
            if child.read().is_dir() {
                return Ok(child);
            }
            Err("Not a directory")
        } else {
            Err("Directory not found")
        }
    }

    pub fn pwd(&self) -> String {
        self.current.read().path()
    }

    pub fn ls(&self) -> Result<Vec<String>, &'static str> {
        if !Authentication::get().read().check_access(&self.current.read(), Read) {
            return Err("Permission denied");
        }
        
        if let Some(files) = self.current.read().get_children() {
            Ok(files.iter().map(|(name, _)| name.clone()).collect())
        } else {
            Ok(Vec::new())
        }
    }

    pub fn mkdir(&mut self, current: Arc<RwLock<FileNode>>, name: &str, permissions: Option<Permissions>) -> Result<(), &'static str> {
        if !Authentication::get().read().check_access(&current.read(), Write) {
            return Err("Permission denied");
        }
        
        let owner_id = Authentication::get().read().get_active_user().read().get_id();
        let group_id = Authentication::get().read().get_active_user().read().get_main_group_id();
        let perms = permissions.unwrap_or_else(Permissions::dir_default);
        
        current.write().add_child(name, Arc::new(RwLock::new(FileNode::Dir {
            name: String::from(name),
            parent: Some(self.current.clone()),
            children: BTreeMap::new(),
            owner_id,
            group_id,
            permissions: perms,
        })))
    }

    pub fn touch(&mut self, current: Arc<RwLock<FileNode>>, name: &str, permissions: Option<Permissions>) -> Result<(), &'static str> {
        // Check if user has write permission in current directory
        if !Authentication::get().read().check_access(&current.read(), Write) {
            return Err("Permission denied");
        }

        let owner_id = Authentication::get().read().get_active_user().read().get_id();
        let group_id = Authentication::get().read().get_active_user().read().get_main_group_id();
        let perms = permissions.unwrap_or_else(Permissions::file_default);
        
        current.write().add_child(name, Arc::new(RwLock::new(FileNode::File {
            name: String::from(name),
            parent: Some(self.current.clone()),
            owner_id,
            group_id,
            permissions: perms,
        })))
    }

    pub fn get_child(&self, starting: Arc<RwLock<FileNode>>, name: &str) -> Option<Arc<RwLock<FileNode>>> {
        if !Authentication::get().read().check_access(&starting.read(), Read) {
            return None;
        }
        if let Some(child) = starting.read().get_child(name) {
            if Authentication::get().read().check_access(&child.read(), Read) {
                return Some(child);
            }
        }
        None
    }

    pub fn remove_child(&mut self, current: Arc<RwLock<FileNode>>, name: &str, recursive: bool) -> Result<(), &'static str> {
        if !Authentication::get().read().check_access(&current.read(), Write) {
            return Err("Permission denied");
        }

        let child = current.read().get_child(name);
        if let Some(child) = child {
            if Authentication::get().read().check_access(&child.read(), Write) {
                if recursive && child.read().is_dir() {
                    current.write().get_children_mut().unwrap().remove(name);
                } else {
                    if child.read().is_dir() {
                        return Err("Directory not empty");
                    } else {
                        current.write().get_children_mut().unwrap().remove(name);
                    }
                }
                Ok(())
            } else {
                Err("Permission denied")
            }
        } else {
            Err("File or directory not found")
        }
    }

    pub fn chmod(&self, file: Arc<RwLock<FileNode>>, permissions: Permissions) -> Result<(), &'static str> {
        let current_user_id = Authentication::get().read().get_active_user().read().get_id();
        let owner_id = file.read().get_owner().read().get_id();

        if current_user_id == owner_id || current_user_id == 0 {
            file.write().set_permissions(permissions);
            // let new_perms = file.read().get_permissions();
            Ok(())
        } else {
            Err("Permission denied")
        }
    }
    
    pub fn chown(&self, file: Arc<RwLock<FileNode>>, new_owner: Option<&str>, new_group: Option<&str>) -> Result<(), &'static str> {
        let current_user_id = Authentication::get().read().get_active_user().read().get_id();
        let owner_id = file.read().get_owner().read().get_id();

        if current_user_id == owner_id || current_user_id == 0 {
            if let Some(new_owner) = new_owner {
                let new_owner = Authentication::get().read().get_user_by_username(new_owner).ok_or("User not found")?;
                file.write().set_owner(new_owner);
            }
            if let Some(new_group) = new_group {
                let new_group = Authentication::get().read().get_group_by_name(new_group).ok_or("Group not found")?;
                file.write().set_group(new_group);
            }
            Ok(())
        } else {
            Err("Permission denied")
        }
    }
    
    // pub fn get_file_info(&self, path: &str) -> Result<(String, String, String, u8, u8, u8), &'static str> {
    //     // Find the file or directory
    //     let mut current = self.current.clone();
    //     if path.starts_with('/') {
    //         current = self.root.clone();
    //     }
    //
    //     let dirs = path.split('/').collect::<Vec<&str>>();
    //     for dir in dirs {
    //         if dir.is_empty() {
    //             continue;
    //         }
    //         if dir == "." {
    //             continue;
    //         } else if dir == ".." {
    //             let parent = match current.read().get_parent() {
    //                 Some(parent) => parent.clone(),
    //                 None => current.clone()
    //             };
    //             current = parent;
    //         } else {
    //             let file = current.read().get_child(dir);
    //             if let Some(file) = file {
    //                 current = file.clone();
    //             } else {
    //                 return Err("File or directory not found");
    //             }
    //         }
    //     }
    //
    //     let current_read = current.read();
    //     let file_type = if current_read.is_dir() { "directory" } else { "file" };
    //     let owner = current_read.get_owner();
    //     let group = current_read.get_group();
    //     let perms = current_read.get_permissions();
    //
    //     Ok((String::from(file_type), owner, group, perms.owner, perms.group, perms.other))
    // }
}