use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use crate::{println};
use crate::shell::Shell;

pub fn echo(shell: &Shell, args: Vec<String>) -> Result<(), String> {
    if args.is_empty() {
        return Err(String::from("Echo requires at least one argument"))
    }

    let mut processed_args = Vec::new();
    let mut next_arg = None;
    for arg in &args {
        if arg.starts_with("${") {
            next_arg = Some(String::from(arg));
            continue;
        } else if let Some(next) = next_arg.take() {
            next_arg = Some(format!("{} {}", next, arg));
            if arg.ends_with('}') {
                processed_args.push(next_arg.clone().unwrap());
                next_arg = None;
            }
        } else {
            processed_args.push(arg.clone());
        }
    }
    if next_arg.is_some() {
        processed_args.push(next_arg.unwrap());
    }
    
    let macros = &shell.macros;
    let processed_args = processed_args.iter()
        .map(|element| {
            let mut result = element.clone();
            if result.starts_with("${") && result.ends_with('}') {
                result = result[2..result.len() - 1].parse().unwrap();
            } else {
                return Ok(result)
            }
            if let Some(macro_value) = macros.get(&result) {
                result = macro_value.clone();
            } else {
                return Err(format!("Unknown macro {}", result))
            }
            Ok(result)
        })
        .collect::<Result<Vec<String>, String>>()?;
    
    println!("{}", processed_args.join(" "));
    Ok(())
}