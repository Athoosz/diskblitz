//! Segunda camada de proteção: mesmo que a interface peça, o backend recusa estes caminhos.

use std::path::Path;

/// Pastas que nunca podem ir para a Lixeira inteiras (o conteúdo delas pode,
/// exceto quando estão em `FORBIDDEN_INSIDE`).
const FORBIDDEN_EXACT_HOME: &[&str] = &[
    "",
    "desktop",
    "documents",
    "downloads",
    "pictures",
    "videos",
    "music",
    "appdata",
    "appdata\\local",
    "appdata\\roaming",
    "appdata\\locallow",
    "onedrive",
    ".cargo",
    ".rustup",
];

/// Nada dentro destes trechos pode ser apagado.
const FORBIDDEN_INSIDE: &[&str] = &[
    "\\program files\\",
    "\\program files (x86)\\",
    "\\programdata\\microsoft\\",
    "\\windows.old\\",
    "\\$recycle.bin\\",
    "\\system volume information\\",
    "\\recovery\\",
    "\\boot\\",
];

const FORBIDDEN_FILES: &[&str] = &["pagefile.sys", "hiberfil.sys", "swapfile.sys", "bootmgr", "ntldr"];

fn norm(p: &Path) -> String {
    let mut s = p.to_string_lossy().replace('/', "\\").to_lowercase();
    while s.len() > 3 && s.ends_with('\\') {
        s.pop();
    }
    s
}

/// Caminho (minúsculo, com `\`) em área de sistema/programas, onde o DiskBlitz nunca oferece
/// apagar: serve para rebaixar achados para "Sistema" em vez de deixá-los parecer selecionáveis.
/// Mesmos critérios de `check_deletable`; `Windows\Temp` (a própria pasta) conta como sistema.
pub fn is_system_path(path_lower: &str) -> bool {
    let p = format!("{path_lower}\\");
    if FORBIDDEN_INSIDE.iter().any(|f| p.contains(f)) {
        return true;
    }
    if let Some(i) = p.find(":\\windows\\") {
        let rest = &p[i + ":\\windows\\".len()..];
        return !(rest.starts_with("temp\\") && rest != "temp\\");
    }
    false
}

/// Verifica se `path` pode ir para a Lixeira. `root` é a pasta analisada.
pub fn check_deletable(path: &Path, root: &Path, home: Option<&Path>) -> Result<(), String> {
    let p = norm(path);
    let r = norm(root);
    let deny = |why: &str| Err(format!("Protegido ({why}): {}", path.display()));

    // Precisa estar DENTRO da pasta analisada (e não ser ela mesma).
    let inside_root = p.len() > r.len()
        && p.starts_with(&r)
        && (r.ends_with('\\') || p.as_bytes()[r.len()] == b'\\');
    if !inside_root {
        return deny("fora da pasta analisada");
    }
    // Raiz de disco: "c:\" ou "c:"
    if path.parent().is_none() || p.len() <= 3 {
        return deny("raiz do disco");
    }
    let with_slash = format!("{p}\\");
    for f in FORBIDDEN_INSIDE {
        if with_slash.contains(f) {
            return deny("pasta do sistema ou de programas");
        }
    }
    // Pasta Windows: só Windows\Temp pode.
    if let Some(i) = with_slash.find(":\\windows\\") {
        let rest = &with_slash[i + ":\\windows\\".len()..];
        if !rest.starts_with("temp\\") || rest == "temp\\" {
            return deny("pasta do Windows");
        }
    }
    let name = p.rsplit('\\').next().unwrap_or("");
    if FORBIDDEN_FILES.contains(&name) {
        return deny("arquivo do sistema");
    }
    if let Some(home) = home {
        let h = norm(home);
        for rel in FORBIDDEN_EXACT_HOME {
            let full = if rel.is_empty() { h.clone() } else { format!("{h}\\{rel}") };
            if p == full {
                return deny("pasta principal do usuário");
            }
        }
        // A própria pasta "Users".
        if let Some(users) = Path::new(&h).parent() {
            if p == norm(users) {
                return deny("pasta de usuários");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(p: &str, root: &str) -> bool {
        check_deletable(Path::new(p), Path::new(root), Some(Path::new("C:\\Users\\ana"))).is_ok()
    }

    #[test]
    fn protege_sistema() {
        assert!(!ok("C:\\Windows", "C:\\"));
        assert!(!ok("C:\\Windows\\System32\\x.dll", "C:\\"));
        assert!(!ok("C:\\Windows\\Temp", "C:\\"), "a pasta Temp em si não");
        assert!(ok("C:\\Windows\\Temp\\lixo.tmp", "C:\\"));
        assert!(!ok("C:\\Program Files\\App\\a.exe", "C:\\"));
        assert!(!ok("C:\\pagefile.sys", "C:\\"));
        assert!(!ok("C:\\Windows.old\\x", "C:\\"));
    }

    #[test]
    fn area_de_sistema_e_reconhecida() {
        assert!(is_system_path("c:\\windows\\memory.dmp"));
        assert!(is_system_path("c:\\windows\\temp"), "a pasta Temp em si");
        assert!(!is_system_path("c:\\windows\\temp\\lixo.tmp"));
        assert!(is_system_path("c:\\program files\\app\\log.txt"));
        assert!(!is_system_path("c:\\users\\ana\\appdata\\local\\temp"));
        assert!(!is_system_path("c:\\git\\windows-tools\\x"), "só a pasta Windows de verdade");
    }

    #[test]
    fn protege_pastas_do_usuario_mas_nao_o_conteudo() {
        assert!(!ok("C:\\Users\\ana", "C:\\"));
        assert!(!ok("C:\\Users\\ana\\Downloads", "C:\\"));
        assert!(!ok("C:\\Users", "C:\\"));
        assert!(ok("C:\\Users\\ana\\Downloads\\setup.exe", "C:\\"));
        assert!(ok("C:\\Users\\ana\\AppData\\Local\\Temp\\x", "C:\\"));
    }

    #[test]
    fn so_dentro_da_pasta_analisada() {
        assert!(ok("C:\\Git\\proj\\node_modules", "C:\\Git"));
        assert!(!ok("C:\\Git", "C:\\Git"), "a própria raiz analisada");
        assert!(!ok("C:\\Gitlab\\x", "C:\\Git"), "prefixo parecido não conta");
        assert!(!ok("D:\\x", "C:\\Git"));
    }
}
