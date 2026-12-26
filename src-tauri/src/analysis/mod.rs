//! Análises sobre a árvore: categorias, lixo conhecido, esquecidos e maiores arquivos.

mod category;
mod forgotten;
mod junk;
mod overview;

pub use category::{category, category_label};
pub use forgotten::{find_forgotten, Forgotten};
pub use junk::{find_junk, JunkHit};
pub use overview::{largest, overview, Filter, Overview};

pub(crate) const DAY: i64 = 86_400;

pub fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::flags;
    use crate::scan::tests::{scan_dir, write};

    #[test]
    fn acha_lixo_com_contexto_e_nao_desce_nele() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        write(&p.join("site/package.json"), 10);
        write(&p.join("site/node_modules/react/index.js"), 3000);
        // node_modules aninhado não deve ser listado duas vezes
        write(&p.join("site/node_modules/x/node_modules/y.js"), 500);
        write(&p.join("rust/Cargo.toml"), 10);
        write(&p.join("rust/target/debug/app.exe"), 4000);
        write(&p.join("fotos/target/foto.jpg"), 999); // sem Cargo.toml: não é lixo

        let t = scan_dir(p);
        let junk = find_junk(&t);
        let ids: Vec<&str> = junk.iter().map(|j| j.rule_id).collect();
        assert_eq!(ids, vec!["rust_target", "node_modules"]);
        assert_eq!(junk[1].size, 3500);
    }

    #[test]
    fn maiores_arquivos_filtram_antes_de_cortar() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("a.bin"), 9000);
        write(&d.path().join("b.bin"), 8000);
        write(&d.path().join("Musica.MP3"), 10);
        let t = scan_dir(d.path());
        let names = |f: Filter| largest(&t, f, 1).into_iter().map(|f| f.name).collect::<Vec<_>>();
        assert_eq!(names(Filter::default()), ["a.bin"]);
        assert_eq!(names(Filter { category: Some("audio"), ..Default::default() }), ["Musica.MP3"]);
        assert_eq!(names(Filter { query: " .mp3 ", ..Default::default() }), ["Musica.MP3"]);
        assert!(names(Filter { min_age_days: 30, ..Default::default() }).is_empty());
    }

    #[test]
    fn esquecidos_respeitam_tamanho_minimo() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("a.bin"), 5000);
        let t = scan_dir(d.path());
        // Arquivo recém-criado: não é esquecido.
        assert!(find_forgotten(&t, 1, 1, 10).is_empty());
    }

    /// Teste manual numa pasta real (só leitura):
    /// `$env:DISKBLITZ_SCAN='C:\Users\voce'; cargo test --release real -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real() {
        let p = std::env::var("DISKBLITZ_SCAN").expect("defina DISKBLITZ_SCAN");
        let t0 = std::time::Instant::now();
        let t = scan_dir(std::path::Path::new(&p));
        println!("varredura: {} nós, {} bytes, {} erros, {:?}", t.nodes.len(), t.root().size, t.errors, t0.elapsed());
        let t1 = std::time::Instant::now();
        let junk = find_junk(&t);
        println!("lixo: {} itens, {} bytes, {:?}", junk.len(), junk.iter().map(|j| j.size).sum::<u64>(), t1.elapsed());
        for j in junk.iter().take(8) {
            println!("  {:>12}  {:<32} {}", j.size, j.rule_name, j.path);
        }
        let est = crate::scan::drive_used(std::path::Path::new(&p));
        if est > 0 {
            println!("estimativa da barra: lido {:.1}% do espaço usado do disco", t.root().size as f64 * 100.0 / est as f64);
        }
        for (i, _) in t.nodes.iter().enumerate().filter(|(_, n)| n.has(flags::DENIED)).take(12) {
            println!("  sem acesso: {}", t.path_of(i as u32).display());
        }
        let f = find_forgotten(&t, 365, 100 * 1024 * 1024, 500);
        println!("esquecidos: {}", f.len());
        let o = overview(&t, 100);
        println!("categorias: {}", o.categories.len());
    }

    #[test]
    fn categorias_por_extensao() {
        assert_eq!(category("Filme.MKV"), "video");
        assert_eq!(category("setup.exe"), "app");
        assert_eq!(category("sem_extensao"), "other");
    }

    #[test]
    fn visao_geral_soma_por_tipo() {
        let d = tempfile::tempdir().unwrap();
        write(&d.path().join("v.mp4"), 1000);
        write(&d.path().join("f.jpg"), 300);
        write(&d.path().join("g.png"), 200);
        let o = overview(&scan_dir(d.path()), 2);
        assert_eq!(o.categories[0].category, "video");
        assert_eq!(o.categories[1].size, 500);
        assert_eq!(o.largest.len(), 2);
        assert_eq!(o.largest[0].size, 1000);
    }
}
