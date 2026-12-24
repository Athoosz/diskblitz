//! Base de conhecimento de "lixo conhecido".
//!
//! Cada regra explica, em linguagem simples, O QUE é o item, SE é seguro apagar
//! e COMO recuperar. As regras olham o contexto: `target/` só é cache do Rust se ao
//! lado existir `Cargo.toml`.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Safety {
    /// Regenerável ou cache: pode ir para a Lixeira sem medo.
    Seguro,
    /// Provavelmente dispensável, mas vale olhar antes.
    Revisar,
    /// Do sistema: só explicamos; use a ferramenta do Windows.
    Sistema,
}

#[derive(Debug)]
pub enum Matcher {
    /// Pasta com este nome (minúsculo). `siblings`: todos precisam existir ao lado.
    /// Um item `"*.ext"` significa "qualquer arquivo com essa extensão".
    Dir { name: &'static str, siblings: &'static [&'static str] },
    /// Pasta com este nome, desde que AO MENOS UM destes arquivos exista ao lado.
    DirAny { name: &'static str, any_sibling: &'static [&'static str] },
    /// Pasta com este nome, só quando o caminho contém este trecho.
    DirIn { name: &'static str, path_contains: &'static str },
    /// Pasta cujo caminho termina com este trecho (minúsculo, separado por `\`).
    PathEnds(&'static str),
    /// Arquivo com este nome exato (minúsculo).
    FileName(&'static str),
    /// Arquivo por extensão, com tamanho/idade mínimos e trecho opcional no caminho.
    FileExt {
        exts: &'static [&'static str],
        min_size: u64,
        min_age_days: u32,
        path_contains: Option<&'static str>,
    },
}

#[derive(Debug)]
pub struct Rule {
    pub id: &'static str,
    pub group: &'static str,
    pub name: &'static str,
    pub what: &'static str,
    pub safety: Safety,
    pub restore: &'static str,
    pub matcher: Matcher,
}

/// Catálogo de regras (dados) em `catalog.rs`; avisos e exclusões em `policy.rs`.
mod catalog;
mod policy;

pub use catalog::RULES;
pub use policy::{allows_partial, caution, is_never_junk};


/// `path_lower` precisa terminar exatamente no item (minúsculo, com `\`).
pub(crate) fn path_ends(path_lower: &str, suffix: &str) -> bool {
    if !path_lower.ends_with(suffix) {
        return false;
    }
    let before = path_lower.len() - suffix.len();
    before == 0 || path_lower.as_bytes()[before - 1] == b'\\'
}

fn sibling_present(siblings_lower: &[String], pattern: &str) -> bool {
    if let Some(ext) = pattern.strip_prefix("*.") {
        siblings_lower
            .iter()
            .any(|s| s.rsplit_once('.').map(|(_, e)| e == ext).unwrap_or(false))
    } else {
        siblings_lower.iter().any(|s| s == pattern)
    }
}

/// Regra para uma pasta. `siblings_lower` inclui a própria pasta.
pub fn match_dir(name_lower: &str, siblings_lower: &[String], path_lower: &str) -> Option<&'static Rule> {
    if is_never_junk(path_lower) {
        return None;
    }
    RULES.iter().find(|r| match &r.matcher {
        Matcher::Dir { name, siblings } => {
            *name == name_lower && siblings.iter().all(|p| sibling_present(siblings_lower, p))
        }
        Matcher::DirAny { name, any_sibling } => {
            *name == name_lower && any_sibling.iter().any(|p| sibling_present(siblings_lower, p))
        }
        Matcher::DirIn { name, path_contains } => *name == name_lower && path_lower.contains(path_contains),
        Matcher::PathEnds(suffix) => path_ends(path_lower, suffix),
        _ => false,
    })
}

/// Regra para um arquivo.
pub fn match_file(name_lower: &str, path_lower: &str, size: u64, age_days: i64) -> Option<&'static Rule> {
    let ext = name_lower.rsplit_once('.').map(|(_, e)| e).unwrap_or("");
    RULES.iter().find(|r| match &r.matcher {
        Matcher::FileName(n) => *n == name_lower,
        Matcher::FileExt { exts, min_size, min_age_days, path_contains } => {
            exts.contains(&ext)
                && size >= *min_size
                && age_days >= *min_age_days as i64
                && path_contains.map(|p| path_lower.contains(p)).unwrap_or(true)
        }
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::catalog::MB;
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn target_so_com_cargo_toml() {
        let com = s(&["target", "cargo.toml", "src"]);
        let sem = s(&["target", "readme.md"]);
        assert_eq!(match_dir("target", &com, "c:\\p\\target").unwrap().id, "rust_target");
        assert!(match_dir("target", &sem, "c:\\p\\target").is_none());
    }

    #[test]
    fn unity_precisa_assets_e_projectsettings() {
        let ok = s(&["library", "assets", "projectsettings"]);
        let falta = s(&["library", "assets"]);
        assert_eq!(match_dir("library", &ok, "c:\\g\\library").unwrap().id, "unity_library");
        assert!(match_dir("library", &falta, "c:\\g\\library").is_none());
    }

    #[test]
    fn dotnet_por_extensao() {
        let ok = s(&["bin", "app.csproj"]);
        assert_eq!(match_dir("bin", &ok, "c:\\x\\bin").unwrap().id, "dotnet_bin");
        assert!(match_dir("bin", &s(&["bin"]), "c:\\x\\bin").is_none());
    }

    #[test]
    fn caminho_respeita_limite_de_pasta() {
        let none: Vec<String> = vec![];
        assert_eq!(
            match_dir("temp", &none, "c:\\users\\ana\\appdata\\local\\temp").unwrap().id,
            "user_temp"
        );
        // "mywindows\temp" não pode casar com "windows\temp"
        assert!(match_dir("temp", &none, "c:\\mywindows\\temp").is_none());
    }

    #[test]
    fn instalador_antigo_so_em_downloads() {
        let p = "c:\\users\\ana\\downloads\\setup.exe";
        assert!(match_file("setup.exe", p, 50 * MB, 60).is_some());
        assert!(match_file("setup.exe", p, 50 * MB, 5).is_none(), "recente demais");
        assert!(match_file("setup.exe", "c:\\jogos\\setup.exe", 50 * MB, 60).is_none());
    }

    #[test]
    fn shaders_exigem_decisao_do_usuario() {
        assert!(caution("nvidia_cache").is_some());
        assert!(caution("d3d_cache").is_some());
        assert!(caution("node_modules").is_none());
        // Quem tem aviso não pode ser "Seguro": o botão "selecionar tudo que é Seguro" os ignora.
        for r in RULES.iter().filter(|r| caution(r.id).is_some() && r.id != "unity_library") {
            assert_eq!(r.safety, Safety::Revisar, "{}", r.id);
        }
    }

    #[test]
    fn pacotes_globais_do_npm_nao_sao_lixo() {
        let s = s(&["node_modules", "package.json"]);
        assert!(match_dir("node_modules", &s, "c:\\users\\ana\\appdata\\roaming\\npm\\node_modules").is_none());
        assert!(match_dir("node_modules", &s, "c:\\program files\\nodejs\\node_modules").is_none());
        // node_modules que faz parte de um app instalado (Electron)
        assert!(match_dir("node_modules", &s, "c:\\users\\ana\\appdata\\local\\programs\\app\\resources\\app\\node_modules").is_none());
        assert!(match_dir("node_modules", &s, "c:\\git\\site\\node_modules").is_some());
        // sem package.json ao lado: não é projeto, não mexe
        assert!(match_dir("node_modules", &super::tests::s(&["node_modules"]), "c:\\git\\x\\node_modules").is_none());
    }

    #[test]
    fn arquivos_de_sistema() {
        assert_eq!(match_file("hiberfil.sys", "c:\\hiberfil.sys", 1, 0).unwrap().safety, Safety::Sistema);
    }

    #[test]
    fn ids_unicos_e_textos_preenchidos() {
        let mut ids = std::collections::HashSet::new();
        for r in RULES {
            assert!(ids.insert(r.id), "id repetido: {}", r.id);
            assert!(!r.what.is_empty() && !r.restore.is_empty() && !r.name.is_empty(), "texto vazio em {}", r.id);
        }
    }

    #[test]
    fn caches_de_apps_e_jogos() {
        let none: Vec<String> = vec![];
        let id = |p: &str| match_dir(p.rsplit('\\').next().unwrap(), &none, p).map(|r| r.id);
        assert_eq!(id("c:\\users\\ana\\appdata\\roaming\\discord\\cache"), Some("discord_cache"));
        assert_eq!(id("d:\\steamlibrary\\steamapps\\shadercache"), Some("steam_shadercache"));
        assert_eq!(id("c:\\users\\ana\\.m2\\repository"), Some("maven"));
        assert_eq!(id("c:\\users\\ana\\.cache\\huggingface"), Some("huggingface"));
        // pasta com o mesmo nome em outro lugar não é lixo
        assert_eq!(id("c:\\meus\\discord\\cache"), None);
    }

    #[test]
    fn firefox_e_caches_de_python_por_nome() {
        let none: Vec<String> = vec![];
        assert_eq!(match_dir("cache2", &none, "c:\\u\\appdata\\local\\mozilla\\firefox\\profiles\\x\\cache2").unwrap().id, "firefox_cache");
        assert_eq!(match_dir(".pytest_cache", &none, "c:\\p\\.pytest_cache").unwrap().id, "pytest_cache");
        assert_eq!(match_dir(".angular", &s(&[".angular", "angular.json"]), "c:\\p\\.angular").unwrap().id, "angular_cache");
        assert!(match_dir(".angular", &s(&[".angular"]), "c:\\p\\.angular").is_none());
    }

    #[test]
    fn disco_do_docker_so_e_explicado() {
        let r = match_file("ext4.vhdx", "c:\\users\\ana\\appdata\\local\\docker\\wsl\\data\\ext4.vhdx", 8 * 1024 * MB, 0).unwrap();
        assert_eq!(r.id, "docker_disk");
        assert_eq!(r.safety, Safety::Sistema);
        assert!(match_file("pequeno.vhdx", "c:\\x\\pequeno.vhdx", 10 * MB, 0).is_none());
    }

    #[test]
    fn download_incompleto_so_se_parado() {
        assert!(match_file("a.crdownload", "c:\\u\\downloads\\a.crdownload", 50 * MB, 10).is_some());
        assert!(match_file("a.crdownload", "c:\\u\\downloads\\a.crdownload", 50 * MB, 0).is_none(), "download em andamento não");
    }

    #[test]
    fn escolhas_do_usuario_pedem_aviso() {
        for id in ["huggingface", "ollama", "spotify_cache", "android_avd", "steam_shadercache"] {
            assert!(caution(id).is_some(), "{id} deveria exigir confirmação");
        }
        assert!(caution("discord_cache").is_none());
    }

    #[test]
    fn nomes_comuns_so_no_contexto_certo() {
        let none: Vec<String> = vec![];
        assert!(match_dir("cache2", &none, "d:\\meus projetos\\cache2").is_none());
        assert!(match_dir(".gradle", &none, "c:\\users\\ana\\.gradle").is_none(), "a pasta do usuário guarda senhas e chaves");
        assert_eq!(match_dir(".gradle", &s(&[".gradle", "settings.gradle.kts"]), "c:\\app\\.gradle").unwrap().id, "gradle");
        assert_eq!(match_dir("caches", &none, "c:\\users\\ana\\.gradle\\caches").unwrap().id, "gradle_caches");
        assert_eq!(match_file("backup.dmp", "d:\\oracle\\backup.dmp", MB, 1).unwrap().safety, Safety::Revisar);
    }

    #[test]
    fn so_caches_podem_ser_limpos_pela_metade() {
        for id in ["node_modules", "rust_target", "venv", "android_avd", "ollama", "gradle"] {
            assert!(!allows_partial(id), "{id} precisa ir inteiro");
        }
        for r in RULES.iter().filter(|r| allows_partial(r.id)) {
            assert!(r.safety != Safety::Sistema);
        }
        assert!(allows_partial("user_temp"));
    }
}
