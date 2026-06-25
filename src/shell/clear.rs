use crate::shell::Shell;
use alloc::string::{String};
use alloc::vec::Vec;
use crate::vga_buffer::clear_screen;

pub fn clear(_: &Shell, _: Vec<String>) -> Result<(), String> {
    clear_screen();
    Ok(())
}