//! Lista de programas instalados (para dar nome real às pastas).

use crate::programs::{self, Installed};

#[tauri::command]
pub fn installed() -> Vec<Installed> {
    programs::list()
}
