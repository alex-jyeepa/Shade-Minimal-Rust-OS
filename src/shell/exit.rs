use crate::shell::Shell;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use crate::filesystem::Authentication;

pub fn exit(_: &Shell, _: Vec<String>) -> Result<(), String> {
    Authentication::get().write().remove_active_user()
        .map_err(|x| x.to_string())
}