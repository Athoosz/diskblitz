//! Mover para a Lixeira "no que der": o que estiver em uso é pulado e o resto segue.
//!
//! O Windows recusa a pasta inteira se UM arquivo dentro dela estiver aberto. Aqui, quando isso
//! acontece, entramos na pasta e tentamos cada item separadamente. A operação real de mover
//! entra por parâmetro (`del`), então a lógica é testada sem mexer na Lixeira de verdade.

use std::fs;
use std::path::{Path, PathBuf};

/// O que aconteceu com um pedido de remoção.
#[derive(Debug, Default)]
pub struct Outcome {
    /// Caminhos mais externos que foram para a Lixeira (um arquivo, ou uma pasta inteira).
    pub moved: Vec<PathBuf>,
    /// Caminhos pulados (em uso, sem permissão...) e o motivo.
    pub failed: Vec<(PathBuf, String)>,
}

/// Pastas do sistema que precisam continuar existindo: só o CONTEÚDO vai para a Lixeira.
pub fn keeps_folder(path: &Path) -> bool {
    let p = path.to_string_lossy().replace('/', "\\").to_lowercase();
    let p = p.trim_end_matches('\\');
    p.ends_with("appdata\\local\\temp") || p.ends_with("windows\\temp")
}

fn is_real_dir(p: &Path) -> bool {
    fs::symlink_metadata(p).map(|m| m.is_dir() && !m.file_type().is_symlink()).unwrap_or(false)
}

/// Move `path` para a Lixeira. Se for uma pasta e o Windows recusar (algo dentro está em uso),
/// tenta o conteúdo item a item. Com `contents_only`, nunca move a própria pasta.
pub fn best_effort(path: &Path, contents_only: bool, del: &dyn Fn(&Path) -> Result<(), String>, out: &mut Outcome) {
    if !contents_only {
        match del(path) {
            Ok(()) => {
                out.moved.push(path.to_path_buf());
                return;
            }
            // Links/junctions e arquivos não têm "dentro" para tentar: pula.
            Err(e) if !is_real_dir(path) => {
                out.failed.push((path.to_path_buf(), e));
                return;
            }
            Err(_) => {}
        }
    }
    match fs::read_dir(path) {
        Ok(rd) => {
            for entry in rd.flatten() {
                best_effort(&entry.path(), false, del, out);
            }
        }
        Err(e) => out.failed.push((path.to_path_buf(), e.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static N: AtomicU32 = AtomicU32::new(0);

    fn scratch() -> PathBuf {
        let d = std::env::temp_dir().join(format!("diskblitz-trasher-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// Simula a Lixeira apagando de verdade (só na pasta de teste); recusa o que se chama `travado*`
    /// e, como o Windows, recusa uma pasta que contenha algo travado.
    fn fake_trash(p: &Path) -> Result<(), String> {
        fn has_locked(p: &Path) -> bool {
            if p.file_name().map(|n| n.to_string_lossy().starts_with("travado")).unwrap_or(false) {
                return true;
            }
            fs::read_dir(p).map(|rd| rd.flatten().any(|e| has_locked(&e.path()))).unwrap_or(false)
        }
        if has_locked(p) {
            return Err("em uso".into());
        }
        if p.is_dir() { fs::remove_dir_all(p) } else { fs::remove_file(p) }.map_err(|e| e.to_string())
    }

    #[test]
    fn pula_o_que_esta_em_uso_e_move_o_resto() {
        let root = scratch();
        let pasta = root.join("pasta");
        fs::create_dir_all(pasta.join("sub")).unwrap();
        fs::write(pasta.join("a.tmp"), b"a").unwrap();
        fs::write(pasta.join("travado.tmp"), b"x").unwrap();
        fs::write(pasta.join("sub").join("b.tmp"), b"b").unwrap();

        let mut out = Outcome::default();
        best_effort(&pasta, false, &fake_trash, &mut out);

        assert_eq!(out.failed.len(), 1, "só o arquivo em uso é pulado");
        assert!(out.failed[0].0.ends_with("travado.tmp"));
        assert!(out.moved.iter().any(|p| p.ends_with("a.tmp")));
        assert!(out.moved.iter().any(|p| p.ends_with("sub")), "a subpasta sem nada em uso vai inteira");
        assert!(pasta.join("travado.tmp").exists(), "o item em uso continua onde estava");
        assert!(!pasta.join("a.tmp").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn pasta_livre_vai_inteira_de_uma_vez() {
        let root = scratch();
        let pasta = root.join("livre");
        fs::create_dir_all(&pasta).unwrap();
        fs::write(pasta.join("a.tmp"), b"a").unwrap();

        let mut out = Outcome::default();
        best_effort(&pasta, false, &fake_trash, &mut out);

        assert_eq!(out.moved, vec![pasta.clone()]);
        assert!(out.failed.is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn contents_only_preserva_a_propria_pasta() {
        let root = scratch();
        let temp = root.join("Temp");
        fs::create_dir_all(&temp).unwrap();
        fs::write(temp.join("a.tmp"), b"a").unwrap();
        fs::write(temp.join("b.tmp"), b"b").unwrap();

        let mut out = Outcome::default();
        best_effort(&temp, true, &fake_trash, &mut out);

        assert_eq!(out.moved.len(), 2);
        assert!(out.failed.is_empty());
        assert!(temp.exists(), "a pasta Temp em si fica");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn reconhece_pastas_que_devem_ficar() {
        assert!(keeps_folder(Path::new("C:\\Users\\ana\\AppData\\Local\\Temp")));
        assert!(keeps_folder(Path::new("C:\\Windows\\Temp\\")));
        assert!(!keeps_folder(Path::new("C:\\Users\\ana\\Downloads")));
        assert!(!keeps_folder(Path::new("C:\\Users\\ana\\AppData\\Local\\Temp\\sub")));
    }
}
