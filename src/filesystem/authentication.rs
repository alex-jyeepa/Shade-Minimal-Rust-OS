use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use lazy_static::lazy_static;
use spin::RwLock;
use crate::filesystem::FileNode;

use rand::rngs::SmallRng;
use rand::{RngCore, SeedableRng};

lazy_static! {
    static ref RNG: RwLock<SmallRng> = RwLock::new(SmallRng::from_seed([0; 32]));
}

pub struct User {
    id: u64,
    main_group_id: u64,
    username: String,
    password_hash: usize,
}

fn hash_password(password: &str) -> usize {
    password.as_bytes().iter().fold(0, |acc, &b| acc ^ b as usize)
}

impl User {
    fn root() -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(Self {
            id: 0,
            main_group_id: 0,
            username: String::from("root"),
            password_hash: 0,
        }))
    }

    fn new(username: &str, password: &str, main_group_id: u64) -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(Self {
            id: RNG.write().next_u64(),
            main_group_id,
            username: String::from(username),
            password_hash: hash_password(password),
        }))
    }

    fn check_password(&self, password: &str) -> bool {
        self.password_hash == hash_password(password)
    }

    pub fn get_username(&self) -> &str {
        &self.username
    }

    pub fn get_id(&self) -> u64 {
        self.id
    }

    pub fn get_main_group_id(&self) -> u64 {
        self.main_group_id
    }
}

pub struct Group {
    id: u64,
    name: String,
    member_ids: BTreeSet<u64>,
}

impl Group {
    fn root() -> Arc<RwLock<Self>> {
        let root = Arc::new(RwLock::new(Self {
            id: 0,
            name: String::from("root"),
            member_ids: BTreeSet::new(),
        }));
        root.write().member_ids.insert(0);

        root
    }

    fn new(name: &str) -> Arc<RwLock<Self>> {
        Arc::new(RwLock::new(Self {
            id: RNG.write().next_u64(),
            name: String::from(name),
            member_ids: BTreeSet::new(),
        }))
    }

    pub fn get_id(&self) -> u64 {
        self.id
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    fn add_member(&mut self, user_id: u64) {
        self.member_ids.insert(user_id);
    }

    fn remove_member(&mut self, user_id: u64) {
        self.member_ids.remove(&user_id);
    }
}

pub struct Authentication {
    users: BTreeMap<u64, Arc<RwLock<User>>>,
    groups: BTreeMap<u64, Arc<RwLock<Group>>>,
    active_users: Vec<Arc<RwLock<User>>>,
}

lazy_static! {
    static ref ROOT: RwLock<Option<Arc<RwLock<User>>>> = RwLock::new(None);
    static ref ROOT_GROUP: RwLock<Option<Arc<RwLock<Group>>>> = RwLock::new(None);
    static ref AUTH: RwLock<Option<Arc<RwLock<Authentication>>>> = RwLock::new(None);
}

#[derive(Clone, Copy, Debug)]
pub enum Permission {
    Read = 0x4,
    Write = 0x2,
    Execute = 0x1,
}

// Permissions structure (Unix-like)
#[derive(Clone, Copy, Debug)]
pub struct Permissions {
    pub owner: u8,  // Read (4), Write (2), Execute (1)
    pub group: u8,  // Read (4), Write (2), Execute (1)
    pub other: u8,  // Read (4), Write (2), Execute (1)
}

impl Permissions {
    pub fn new(owner: u8, group: u8, other: u8) -> Self {
        Self { owner, group, other }
    }

    // Default dir permissions (755 - rwxr-xr-x)
    pub fn dir_default() -> Self {
        Self { owner: 7, group: 5, other: 5 }
    }

    // Default file permissions (644 - rw-r--r--)
    pub fn file_default() -> Self {
        Self { owner: 6, group: 4, other: 4 }
    }
}

impl Authentication {
    pub fn init() {
        ROOT.write().replace(User::root());
        ROOT_GROUP.write().replace(Group::root());


        let auth = Arc::new(RwLock::new(Self {
            users: BTreeMap::new(),
            groups: BTreeMap::new(),
            active_users: vec![ROOT.read().clone().unwrap()],
        }));

        auth.write().users.insert(0, ROOT.read().clone().unwrap());
        auth.write().groups.insert(0, Arc::new(RwLock::new(Group {
            id: 0,
            name: String::from("root"),
            member_ids: BTreeSet::new(),
        })));

        AUTH.write().replace(auth);
    }

    pub fn get() -> Arc<RwLock<Authentication>> {
        AUTH.read().clone().unwrap()
    }

    pub fn destroy() {
        AUTH.write().take();
        ROOT.write().take();
        ROOT_GROUP.write().take();
    }

    pub fn get_user_by_id(&self, id: u64) -> Option<Arc<RwLock<User>>> {
        self.users.get(&id).cloned()
    }

    pub fn get_user_by_username(&self, username: &str) -> Option<Arc<RwLock<User>>> {
        self.users.values().find(|user| user.read().username == username).cloned()
    }

    pub fn get_group_by_id(&self, id: u64) -> Option<Arc<RwLock<Group>>> {
        self.groups.get(&id).cloned()
    }

    pub fn get_group_by_name(&self, name: &str) -> Option<Arc<RwLock<Group>>> {
        self.groups.values().find(|group| group.read().name == name).cloned()
    }

    // Check if user has access to file based on permissions
    pub fn check_access(&self, file: &FileNode, access_type: Permission) -> bool {
        let active_user = self.active_users.last().unwrap().read();
        let perms = file.get_permissions();
        
        // Owner access
        let owner = file.get_owner();
        if active_user.id == owner.read().id {
            return (perms.owner & access_type as u8) == access_type as u8;
        }

        // Group access
        let group = file.get_group();
        if let Some(group) = self.groups.get(&group.read().id) {
            if group.read().member_ids.contains(&active_user.id) {
                return (perms.group & access_type as u8) == access_type as u8;
            }
        }

        // Other access
        (perms.other & access_type as u8) == access_type as u8
    }

    pub fn add_user(&mut self, username: &str, password: &str) -> Result<(), &'static str> {
        match self.get_user_by_username(username) {
            Some(_) => return Err("User already exists"),
            None => {}
        }

        let group = Group::new(username);
        let user = User::new(username, password, group.read().id);

        self.users.insert(user.read().id, user.clone());
        self.groups.insert(group.read().id, group.clone());
        user.write().main_group_id = group.read().id;
        group.write().add_member(user.read().id);
        Ok(())
    }

    pub fn add_group(&mut self, group_name: &str) -> Result<(), &'static str> {
        match self.get_group_by_name(group_name) {
            Some(_) => return Err("Group already exists"),
            None => {}
        }

        let group = Group::new(group_name);
        self.groups.insert(group.read().id, group.clone());
        Ok(())
    }

    pub fn get_active_user(&self) -> Arc<RwLock<User>> {
        self.active_users.last().unwrap().clone()
    }

    pub fn set_active_user(&mut self, username: &str, password: &str) -> Result<(), &'static str> {
        let user = self.get_user_by_username(username);
        if let Some(user) = user {
            if user.read().check_password(password) {
                self.active_users.push(user.clone());
                Ok(())
            } else {
                Err("Invalid password")
            }
        } else {
            Err("User not found")
        }
    }
    
        pub fn remove_group(&mut self, group_name: &str) -> Result<(), &'static str> {
            let group = match self.get_group_by_name(group_name) {
                Some(g) => g,
                None => return Err("Group not found"),
            };
            
            let group_id = group.read().get_id();
            
            // Don't allow removing groups that users depend on as their main group
            for user in self.users.values() {
                if user.read().get_main_group_id() == group_id {
                    return Err("Cannot remove group: it is a primary group for some users");
                }
            }
            
            self.groups.remove(&group_id);
            Ok(())
        }
        
        pub fn add_user_to_group(&mut self, username: &str, group_name: &str) -> Result<(), &'static str> {
            let user = match self.get_user_by_username(username) {
                Some(u) => u,
                None => return Err("User not found"),
            };
            
            let group = match self.get_group_by_name(group_name) {
                Some(g) => g,
                None => return Err("Group not found"),
            };
            
            let user_id = user.read().get_id();
            group.write().add_member(user_id);
            
            Ok(())
        }
        
        pub fn remove_user_from_group(&mut self, username: &str, group_name: &str) -> Result<(), &'static str> {
            let user = match self.get_user_by_username(username) {
                Some(u) => u,
                None => return Err("User not found"),
            };
            
            let group = match self.get_group_by_name(group_name) {
                Some(g) => g,
                None => return Err("Group not found"),
            };
            
            // Don't allow removing from primary group
            if user.read().get_main_group_id() == group.read().get_id() {
                return Err("Cannot remove user from their primary group");
            }
            
            let user_id = user.read().get_id();
            group.write().remove_member(user_id);
            
            Ok(())
        }

    pub fn remove_active_user(&mut self) -> Result<(), &'static str> {
        if self.active_users.len() == 1 {
            return Err("Cannot log out root user");
        }
        self.active_users.pop();
        Ok(())
    }
    
}