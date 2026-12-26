//! Programas instalados, lidos do Registro do Windows (chave `Uninstall`).
//! Só leitura. Serve para dar o nome real à pasta de um programa, em vez de só o caminho.

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Installed {
    pub name: String,
    /// Pasta onde o programa foi instalado (quando o instalador informa).
    pub location: Option<String>,
    /// Tamanho informado pelo instalador, em bytes (0 quando não informa).
    pub size: u64,
}

/// Decide se uma entrada do Registro é um programa de verdade. Atualizações do Windows,
/// componentes de sistema e complementos de outro programa ficam de fora.
pub fn to_installed(
    name: &str,
    location: Option<&str>,
    size_kb: Option<u32>,
    system_component: bool,
    has_parent: bool,
) -> Option<Installed> {
    let name = name.trim();
    let noise = ["Update for ", "Security Update", "Hotfix", "Update for Microsoft"];
    if name.is_empty() || system_component || has_parent || noise.iter().any(|n| name.starts_with(n)) {
        return None;
    }
    let location = location
        .map(|l| l.trim().trim_matches('"').trim_end_matches('\\').to_string())
        .filter(|l| !l.is_empty());
    Some(Installed { name: name.to_string(), location, size: u64::from(size_kb.unwrap_or(0)) * 1024 })
}

#[cfg(windows)]
pub fn list() -> Vec<Installed> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
    use winreg::RegKey;

    const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
    const UNINSTALL_32: &str = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
    let roots = [
        (HKEY_LOCAL_MACHINE, UNINSTALL),
        (HKEY_LOCAL_MACHINE, UNINSTALL_32),
        (HKEY_CURRENT_USER, UNINSTALL),
    ];
    let mut out = Vec::new();
    for (hive, path) in roots {
        let Ok(key) = RegKey::predef(hive).open_subkey_with_flags(path, KEY_READ) else { continue };
        for sub in key.enum_keys().flatten() {
            let Ok(k) = key.open_subkey_with_flags(&sub, KEY_READ) else { continue };
            let name: Option<String> = k.get_value("DisplayName").ok();
            let loc: Option<String> = k.get_value("InstallLocation").ok();
            let size: Option<u32> = k.get_value("EstimatedSize").ok();
            let system: u32 = k.get_value("SystemComponent").unwrap_or(0);
            let parent: Option<String> = k.get_value("ParentKeyName").ok();
            if let Some(p) = name.and_then(|n| to_installed(&n, loc.as_deref(), size, system == 1, parent.is_some())) {
                out.push(p);
            }
        }
    }
    out.sort_by_key(|p| p.name.to_lowercase());
    out.dedup_by(|a, b| a.name == b.name && a.location == b.location);
    out
}

#[cfg(not(windows))]
pub fn list() -> Vec<Installed> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_entradas_que_sao_programas_entram() {
        assert!(to_installed("", None, None, false, false).is_none());
        assert!(to_installed("Update for Windows 10", None, None, false, false).is_none());
        assert!(to_installed("Driver", None, None, true, false).is_none());
        assert!(to_installed("Complemento", None, None, false, true).is_none());
        let p = to_installed(" Steam ", Some("\"C:\\Program Files (x86)\\Steam\\\""), Some(2048), false, false).unwrap();
        assert_eq!(p.name, "Steam");
        assert_eq!(p.location.as_deref(), Some("C:\\Program Files (x86)\\Steam"));
        assert_eq!(p.size, 2048 * 1024);
    }

    #[cfg(windows)]
    #[test]
    fn le_o_registro_do_windows() {
        // Qualquer PC Windows tem programas instalados; o teste confirma que a leitura funciona.
        assert!(!list().is_empty());
    }
}
