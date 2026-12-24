//! Políticas: avisos de "decisão sua" e o que NUNCA é lixo.

use super::path_ends;

/// Aviso extra para quando apagar é uma ESCOLHA do usuário: não há perda de dados, mas o custo de
/// recriar depende de quais jogos/projetos a pessoa usa. A interface exige confirmação explícita.
pub fn caution(rule_id: &str) -> Option<&'static str> {
    match rule_id {
        "nvidia_cache" | "d3d_cache" | "steam_shadercache" => Some(
            "Alguns jogos (principalmente os mais novos e pesados) recompilam os shaders na primeira vez \
             que você joga depois da limpeza. Isso pode causar travadinhas e telas de carregamento bem \
             mais longas até o cache se formar de novo. Se você joga um jogo assim com frequência, \
             prefira manter. Se não joga mais, ou precisa do espaço, pode apagar. Saves e configurações \
             não ficam aqui e não são afetados.",
        ),
        "unity_library" => Some(
            "Em projetos grandes, o Unity pode levar de alguns minutos a bastante tempo para reimportar \
             tudo na próxima vez que o projeto for aberto. Se você não vai abrir esse projeto tão cedo, \
             vale limpar.",
        ),
        "huggingface" | "ollama" | "torch_cache" => Some(
            "Modelos de IA costumam ser arquivos de vários GB. Apagar não perde seus programas, mas \
             baixar de novo pode levar bastante tempo e internet. Se você ainda usa algum desses \
             modelos, prefira manter.",
        ),
        "spotify_cache" => Some(
            "As músicas que você baixou para ouvir offline também ficam aqui e precisarão ser \
             baixadas de novo.",
        ),
        "android_avd" => Some(
            "Cada emulador guarda os apps e dados instalados nele. Se você ainda usa algum, os dados \
             de dentro dele serão perdidos.",
        ),
        _ => None,
    }
}


/// Caches feitos de arquivos independentes: mover só uma parte não quebra nada.
/// Qualquer outra regra (dependências, builds, ambientes, modelos) vai inteira ou não vai.
pub fn allows_partial(rule_id: &str) -> bool {
    matches!(
        rule_id,
        "user_temp" | "win_temp" | "chrome_cache" | "edge_cache" | "chrome_code_cache" | "chrome_gpu_cache"
            | "edge_code_cache" | "edge_gpu_cache" | "brave_cache" | "firefox_cache" | "inetcache"
            | "discord_cache" | "discord_code" | "slack_cache" | "teams_cache" | "spotify_cache"
            | "steam_htmlcache" | "steam_shadercache" | "nvidia_cache" | "d3d_cache" | "vscode_cache"
            | "vscode_cached_data" | "adobe_media_cache" | "adobe_media_db" | "crash_dumps" | "wer_user"
    )
}

/// Parece lixo pelo nome, mas NÃO é: são programas instalados, não caches.
/// Ex.: `npm install -g` guarda CLIs (inclusive ferramentas que você usa todo dia) aqui.
const NEVER_JUNK: &[&str] = &[
    "appdata\\roaming\\npm\\node_modules",
    "nodejs\\node_modules",
    "appdata\\local\\pnpm\\global",
    "appdata\\roaming\\nvm",
    ".vscode\\extensions",
];

/// Locais de programas instalados: nada dentro deles é tratado como lixo de projeto
/// (apps Electron, por exemplo, trazem um `node_modules` que faz parte do programa).
const NEVER_JUNK_INSIDE: &[&str] = &[
    "\\appdata\\local\\programs\\",
    "\\program files\\",
    "\\program files (x86)\\",
    "\\windowsapps\\",
    "\\resources\\app\\",
    "\\appdata\\roaming\\npm\\",
    "\\.vscode\\extensions\\",
];

pub fn is_never_junk(path_lower: &str) -> bool {
    if NEVER_JUNK.iter().any(|s| path_ends(path_lower, s)) {
        return true;
    }
    let with_slash = format!("{path_lower}\\");
    NEVER_JUNK_INSIDE.iter().any(|s| with_slash.contains(s))
}
