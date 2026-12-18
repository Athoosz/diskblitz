//! Catálogo de regras de lixo conhecido (só dados).

use super::{Matcher, Rule, Safety};

pub(super) const MB: u64 = 1024 * 1024;
const DEV: &str = "Desenvolvimento";
const CACHE: &str = "Caches e temporários";
const SYS: &str = "Sistema";
const DL: &str = "Downloads antigos";
const LOGS: &str = "Logs e despejos";

pub static RULES: &[Rule] = &[
    // ---------- Desenvolvimento ----------
    Rule {
        id: "node_modules", group: DEV, name: "Dependências Node (node_modules)",
        what: "Bibliotecas JavaScript baixadas pelo npm/yarn/pnpm para um projeto. Costuma ser enorme e é 100% baixável de novo.",
        safety: Safety::Seguro, restore: "Rode `npm install` (ou yarn/pnpm) na pasta do projeto.",
        matcher: Matcher::Dir { name: "node_modules", siblings: &["package.json"] },
    },
    Rule {
        id: "rust_target", group: DEV, name: "Build do Rust (target)",
        what: "Arquivos compilados de um projeto Rust. São gerados de novo ao compilar.",
        safety: Safety::Seguro, restore: "Rode `cargo build` no projeto (a primeira compilação demora mais).",
        matcher: Matcher::Dir { name: "target", siblings: &["cargo.toml"] },
    },
    Rule {
        id: "unity_library", group: DEV, name: "Cache do Unity (Library)",
        what: "Cache de importação de um projeto Unity. Não contém seu trabalho: o Unity recria a partir de Assets.",
        safety: Safety::Seguro, restore: "Abra o projeto no Unity; ele reimporta tudo (pode demorar alguns minutos).",
        matcher: Matcher::Dir { name: "library", siblings: &["assets", "projectsettings"] },
    },
    Rule {
        id: "dotnet_obj", group: DEV, name: "Build .NET (obj)",
        what: "Arquivos intermediários de compilação de um projeto C#/.NET.",
        safety: Safety::Seguro, restore: "Compile de novo (`dotnet build` ou Visual Studio).",
        matcher: Matcher::Dir { name: "obj", siblings: &["*.csproj"] },
    },
    Rule {
        id: "dotnet_bin", group: DEV, name: "Build .NET (bin)",
        what: "Executáveis gerados ao compilar um projeto C#/.NET.",
        safety: Safety::Seguro, restore: "Compile de novo (`dotnet build` ou Visual Studio).",
        matcher: Matcher::Dir { name: "bin", siblings: &["*.csproj"] },
    },
    Rule {
        id: "pycache", group: DEV, name: "Cache do Python (__pycache__)",
        what: "Versões pré-compiladas de scripts Python. O Python recria automaticamente.",
        safety: Safety::Seguro, restore: "Nada a fazer: é recriado ao rodar o script.",
        matcher: Matcher::Dir { name: "__pycache__", siblings: &[] },
    },
    Rule {
        id: "gradle", group: DEV, name: "Cache do Gradle (.gradle)",
        what: "Cache de build de projetos Android/Java/Kotlin.",
        safety: Safety::Seguro, restore: "É recriado no próximo build do Gradle.",
        matcher: Matcher::Dir { name: ".gradle", siblings: &[] },
    },
    Rule {
        id: "next", group: DEV, name: "Build do Next.js (.next)",
        what: "Saída de build/cache de um projeto Next.js.",
        safety: Safety::Seguro, restore: "Rode `npm run build` ou `npm run dev`.",
        matcher: Matcher::Dir { name: ".next", siblings: &["package.json"] },
    },
    Rule {
        id: "nuxt", group: DEV, name: "Build do Nuxt (.nuxt)",
        what: "Saída de build/cache de um projeto Nuxt.",
        safety: Safety::Seguro, restore: "Rode `npm run dev` ou `npm run build`.",
        matcher: Matcher::Dir { name: ".nuxt", siblings: &["package.json"] },
    },
    Rule {
        id: "parcel", group: DEV, name: "Cache do Parcel (.parcel-cache)",
        what: "Cache do empacotador Parcel.",
        safety: Safety::Seguro, restore: "É recriado no próximo build.",
        matcher: Matcher::Dir { name: ".parcel-cache", siblings: &[] },
    },
    Rule {
        id: "turbo", group: DEV, name: "Cache do Turborepo (.turbo)",
        what: "Cache de tarefas do Turborepo.",
        safety: Safety::Seguro, restore: "É recriado no próximo build.",
        matcher: Matcher::Dir { name: ".turbo", siblings: &[] },
    },
    Rule {
        id: "venv", group: DEV, name: "Ambiente virtual Python (.venv)",
        what: "Cópia do Python e das bibliotecas de um projeto. Pode ser recriado, mas confirme que existe um requirements.txt/pyproject.",
        safety: Safety::Revisar, restore: "`python -m venv .venv` e depois `pip install -r requirements.txt`.",
        matcher: Matcher::Dir { name: ".venv", siblings: &[] },
    },
    Rule {
        id: "js_dist", group: DEV, name: "Saída de build JS (dist)",
        what: "Arquivos gerados pelo build de um projeto JavaScript. Normalmente recriados, mas alguns projetos guardam entregas aqui.",
        safety: Safety::Revisar, restore: "Rode `npm run build`.",
        matcher: Matcher::Dir { name: "dist", siblings: &["package.json"] },
    },
    Rule {
        id: "npm_cache", group: DEV, name: "Cache do npm",
        what: "Cópias de pacotes que o npm já baixou, para instalar mais rápido.",
        safety: Safety::Seguro, restore: "O npm baixa de novo quando precisar.",
        matcher: Matcher::PathEnds("appdata\\local\\npm-cache"),
    },
    Rule {
        id: "pip_cache", group: DEV, name: "Cache do pip",
        what: "Pacotes Python já baixados pelo pip.",
        safety: Safety::Seguro, restore: "O pip baixa de novo quando precisar.",
        matcher: Matcher::PathEnds("appdata\\local\\pip\\cache"),
    },
    Rule {
        id: "nuget", group: DEV, name: "Pacotes NuGet globais",
        what: "Cache global de pacotes .NET. Todos os projetos baixam de novo quando precisarem.",
        safety: Safety::Revisar, restore: "Rode `dotnet restore` nos projetos.",
        matcher: Matcher::PathEnds(".nuget\\packages"),
    },
    Rule {
        id: "cargo_registry", group: DEV, name: "Registro do Cargo",
        what: "Código-fonte de crates Rust já baixados.",
        safety: Safety::Revisar, restore: "O Cargo baixa de novo no próximo build.",
        matcher: Matcher::PathEnds(".cargo\\registry"),
    },
    // ---------- Caches e temporários ----------
    Rule {
        id: "user_temp", group: CACHE, name: "Temporários do usuário",
        what: "Arquivos temporários criados por programas e instaladores. Arquivos em uso serão ignorados.",
        safety: Safety::Seguro, restore: "Não precisa: são temporários.",
        matcher: Matcher::PathEnds("appdata\\local\\temp"),
    },
    Rule {
        id: "win_temp", group: CACHE, name: "Temporários do Windows",
        what: "Arquivos temporários do sistema (pode exigir executar como administrador).",
        safety: Safety::Seguro, restore: "Não precisa: são temporários.",
        matcher: Matcher::PathEnds("windows\\temp"),
    },
    Rule {
        id: "chrome_cache", group: CACHE, name: "Cache do Chrome",
        what: "Cópias de páginas e imagens para o Chrome abrir sites mais rápido. Feche o navegador antes.",
        safety: Safety::Seguro, restore: "O navegador recria enquanto você navega.",
        matcher: Matcher::PathEnds("google\\chrome\\user data\\default\\cache"),
    },
    Rule {
        id: "edge_cache", group: CACHE, name: "Cache do Edge",
        what: "Cópias de páginas e imagens para o Edge abrir sites mais rápido. Feche o navegador antes.",
        safety: Safety::Seguro, restore: "O navegador recria enquanto você navega.",
        matcher: Matcher::PathEnds("microsoft\\edge\\user data\\default\\cache"),
    },
    Rule {
        id: "vscode_cache", group: CACHE, name: "Cache do VS Code",
        what: "Dados em cache do editor VS Code.",
        safety: Safety::Seguro, restore: "O VS Code recria ao abrir.",
        matcher: Matcher::PathEnds("appdata\\roaming\\code\\cache"),
    },
    Rule {
        id: "vscode_cached_data", group: CACHE, name: "Dados em cache do VS Code",
        what: "Versões antigas de dados compilados do VS Code.",
        safety: Safety::Seguro, restore: "O VS Code recria ao abrir.",
        matcher: Matcher::PathEnds("appdata\\roaming\\code\\cacheddata"),
    },
    Rule {
        id: "d3d_cache", group: CACHE, name: "Cache de shaders do DirectX",
        what: "Shaders já compilados para os seus jogos e apps. Nada se perde, mas apagar tem um custo: nos próximos jogos haverá travadinhas e telas de carregamento mais longas até tudo ser recompilado.",
        safety: Safety::Revisar, restore: "Recriado sozinho durante o jogo, mas a primeira execução de cada jogo fica mais lenta.",
        matcher: Matcher::PathEnds("appdata\\local\\d3dscache"),
    },
    Rule {
        id: "nvidia_cache", group: CACHE, name: "Cache de shaders da NVIDIA",
        what: "Shaders já compilados pela placa NVIDIA para os seus jogos. É o que evita travadas e carregamentos longos. Apagar é seguro, mas o custo é ter de recompilar tudo jogando. Um cache muito grande costuma ser de jogos que você já não usa: o limite pode ser reduzido no Painel de Controle da NVIDIA (\"Tamanho do cache de shaders\").",
        safety: Safety::Revisar, restore: "Recriado sozinho durante o jogo, mas a primeira execução de cada jogo fica mais lenta.",
        matcher: Matcher::PathEnds("appdata\\local\\nvidia\\dxcache"),
    },
    Rule {
        id: "crash_dumps", group: LOGS, name: "Despejos de falhas (CrashDumps)",
        what: "Cópias da memória de programas que travaram. Só servem para desenvolvedores investigarem a falha.",
        safety: Safety::Seguro, restore: "Não precisa.",
        matcher: Matcher::PathEnds("appdata\\local\\crashdumps"),
    },
    // ---------- Sistema (apenas explicamos) ----------
    Rule {
        id: "windows_old", group: SYS, name: "Windows anterior (Windows.old)",
        what: "Cópia da versão anterior do Windows, mantida após uma atualização para permitir voltar atrás.",
        safety: Safety::Sistema, restore: "Remova pela Limpeza de Disco → \"Limpar arquivos do sistema\" → \"Instalações anteriores do Windows\".",
        matcher: Matcher::Dir { name: "windows.old", siblings: &[] },
    },
    Rule {
        id: "update_cache", group: SYS, name: "Downloads do Windows Update",
        what: "Atualizações do Windows já baixadas.",
        safety: Safety::Sistema, restore: "Use a Limpeza de Disco → \"Limpeza do Windows Update\".",
        matcher: Matcher::PathEnds("windows\\softwaredistribution\\download"),
    },
    Rule {
        id: "recycle_bin", group: SYS, name: "Lixeira",
        what: "Itens que você já apagou e ainda estão na Lixeira.",
        safety: Safety::Sistema, restore: "Abra a Lixeira e esvazie (ou restaure o que precisar).",
        matcher: Matcher::Dir { name: "$recycle.bin", siblings: &[] },
    },
    Rule {
        id: "hiberfil", group: SYS, name: "Arquivo de hibernação",
        what: "Guarda a memória quando o PC hiberna. Do tamanho de boa parte da sua RAM.",
        safety: Safety::Sistema, restore: "Para desativar a hibernação: `powercfg /h off` em um terminal de administrador.",
        matcher: Matcher::FileName("hiberfil.sys"),
    },
    Rule {
        id: "pagefile", group: SYS, name: "Arquivo de paginação",
        what: "Memória virtual do Windows. Não apague: o Windows gerencia o tamanho.",
        safety: Safety::Sistema, restore: "Ajuste em Sistema → Configurações avançadas → Desempenho → Memória virtual.",
        matcher: Matcher::FileName("pagefile.sys"),
    },
    Rule {
        id: "swapfile", group: SYS, name: "Arquivo de troca",
        what: "Usado pelo Windows para apps da Store. Gerenciado pelo sistema.",
        safety: Safety::Sistema, restore: "Gerenciado automaticamente pelo Windows.",
        matcher: Matcher::FileName("swapfile.sys"),
    },
    // ---------- Arquivos ----------
    Rule {
        id: "dmp", group: LOGS, name: "Despejo de memória (.dmp)",
        what: "Cópia da memória gerada quando algo travou. Útil só para diagnóstico.",
        safety: Safety::Seguro, restore: "Não precisa.",
        matcher: Matcher::FileExt { exts: &["dmp"], min_size: 0, min_age_days: 0, path_contains: None },
    },
    Rule {
        id: "big_logs", group: LOGS, name: "Logs grandes",
        what: "Arquivos de registro (log) grandes. Programas costumam criar novos sozinhos.",
        safety: Safety::Revisar, restore: "O programa cria um novo log quando precisar.",
        matcher: Matcher::FileExt { exts: &["log"], min_size: 20 * MB, min_age_days: 0, path_contains: None },
    },
    Rule {
        id: "old_installers", group: DL, name: "Instaladores antigos em Downloads",
        what: "Instaladores e imagens de disco baixados há mais de 30 dias. Depois de instalar, normalmente não são mais necessários.",
        safety: Safety::Revisar, restore: "Baixe de novo no site oficial se precisar.",
        matcher: Matcher::FileExt {
            exts: &["exe", "msi", "msix", "iso", "img"],
            min_size: 5 * MB,
            min_age_days: 30,
            path_contains: Some("\\downloads\\"),
        },
    },
    Rule {
        id: "old_archives", group: DL, name: "Compactados antigos em Downloads",
        what: "Arquivos .zip/.rar/.7z baixados há mais de 90 dias. Muitas vezes já foram extraídos.",
        safety: Safety::Revisar, restore: "Baixe de novo, se precisar.",
        matcher: Matcher::FileExt {
            exts: &["zip", "rar", "7z"],
            min_size: 20 * MB,
            min_age_days: 90,
            path_contains: Some("\\downloads\\"),
        },
    },
];
