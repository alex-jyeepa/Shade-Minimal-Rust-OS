pub mod echo;
pub mod useradd;
pub mod mkdir; 
pub mod su;
pub mod ls;
pub mod cd;
pub mod chown;
pub mod chmod;
pub mod clear;
pub mod touch;
pub mod rm;
pub mod exit;
pub mod groupadd;
pub mod groupdel;
pub mod usermod;

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use crate::filesystem::{Authentication, FileSystem};
use crate::{print, println};

pub struct Shell {
    pub current_command: String,
    pub history: Vec<String>,
    last_input: Option<char>,
    known_commands: BTreeMap<String, fn(&Shell, Vec<String>) -> Result<(), String>>,
    macros: BTreeMap<String, String>,
}

impl Shell {
    pub fn get_current_command(&self) -> String {
        self.current_command.clone()
    }
    
    pub fn new() -> Self {
        Shell {
            current_command: String::new(),
            history: Vec::new(),
            last_input: None,
            known_commands: BTreeMap::new(),
            macros: BTreeMap::new(),
        }
    }

    pub fn register_command(&mut self, name: String, func: fn(&Shell, Vec<String>) -> Result<(), String>) {
        self.known_commands.insert(name, func);
    }

    pub fn input(&mut self, c: char) {
        if let Some(character) = self.last_input.clone() {
            if character == '\\' && c == '\n' {
                self.current_command.pop();
                self.current_command.push(' ');
                self.last_input = None;
                return;
            } else {
                self.last_input = None;
            }
        }
        if c == '\n' {
            self.execute_command();
            self.history.push(self.current_command.clone());
            self.current_command.clear();
        } else if c == '\x08' {
            self.current_command.pop();
        } else {
            self.current_command.push(c);
        }
    }

    pub fn print_prompt(&self) {
        let current_user = Authentication::get().read().get_active_user();
        let current_dir = FileSystem::get().read().get_current();
        print!("{}@sisoOS {} $ ", current_user.read().get_username(), current_dir.read().get_name());
    }

    pub fn execute_command(&mut self) {
        let command_trimmed = self.get_current_command().trim().to_string();
        if command_trimmed.is_empty() {
            return;
        }
        let command = command_trimmed.split(' ').collect::<Vec<&str>>();

        let res = self.register_macro(&*command_trimmed);
        if res.is_ok() { return }

        let command_name = command[0];
        let args = command[1..].iter()
            .map(|&s| String::from(s))
            .filter(|s| !s.is_empty())
            .collect::<Vec<String>>();

        if let Some(&func) = self.known_commands.get(command_name) {
            match func(self, args) {
                Ok(_) => {}
                Err(e) => {
                    println!("Error: {}", e);
                }
            }
        } else {
            println!("Unknown command: {}", command_name);
        }

        self.print_prompt();
    }

    fn register_macro(&mut self, register_command: &str) -> Result<(), ()> {
        // Check if the command is a macro ${macro_name}=macro value
        if let Some((macro_name, macro_value)) = register_command.split_once('=') {
            return if macro_name.starts_with("${") && macro_name.ends_with('}') {
                let macro_name = macro_name[2..macro_name.len() - 1].to_string();
                let macro_value = macro_value.trim().to_string();
                self.macros.insert(macro_name.clone(), macro_value.clone());
                Ok(())
            } else {
                Err(())
            }
        }
        Err(())
    }
}