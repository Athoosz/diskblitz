//! Catálogo de regras de lixo conhecido (só dados).

use super::{Matcher, Rule, Safety};

pub(super) const MB: u64 = 1024 * 1024;
const DEV: &str = "Desenvolvimento";
const CACHE: &str = "Caches e temporários";
const SYS: &str = "Sistema";
const DL: &str = "Downloads antigos";
const LOGS: &str = "Logs e despejos";
const APPS: &str = "Apps e jogos";
const AI: &str = "Modelos de IA";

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
        matcher: Matcher::DirAny { name: ".gradle", any_sibling: &["build.gradle", "build.gradle.kts", "settings.gradle", "settings.gradle.kts"] },
    },
    Rule {
        id: "gradle_caches", group: DEV, name: "Bibliotecas baixadas pelo Gradle",
        what: "Dependências e resultados de build guardados pelo Gradle para todos os projetos. Suas senhas e chaves do Gradle ficam fora desta pasta.",
        safety: Safety::Seguro, restore: "O Gradle baixa de novo no próximo build (precisa de internet).",
        matcher: Matcher::PathEnds(".gradle\\caches"),
    },
    Rule {
        id: "gradle_wrapper", group: DEV, name: "Versões do Gradle baixadas",
        what: "Cópias do próprio Gradle baixadas pelos projetos.",
        safety: Safety::Seguro, restore: "É baixado de novo no próximo build.",
        matcher: Matcher::PathEnds(".gradle\\wrapper\\dists"),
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
    Rule {
        id: "maven", group: DEV, name: "Repositório local do Maven",
        what: "Bibliotecas Java já baixadas pelo Maven. Só ficam aqui as que o Maven pode baixar de novo.",
        safety: Safety::Revisar, restore: "O Maven baixa de novo no próximo build (precisa de internet). Artefatos instalados só localmente (`mvn install`) seriam perdidos.",
        matcher: Matcher::PathEnds(".m2\\repository"),
    },
    Rule {
        id: "yarn_cache", group: DEV, name: "Cache do Yarn",
        what: "Cópias de pacotes que o Yarn já baixou, para instalar mais rápido.",
        safety: Safety::Seguro, restore: "O Yarn baixa de novo quando precisar.",
        matcher: Matcher::PathEnds("appdata\\local\\yarn\\cache"),
    },
    Rule {
        id: "pnpm_store", group: DEV, name: "Armazém do pnpm",
        what: "Pacotes compartilhados pelo pnpm entre seus projetos. Os projetos continuam funcionando, mas o pnpm precisará baixar de novo na próxima instalação.",
        safety: Safety::Revisar, restore: "Rode `pnpm install` nos projetos; ele baixa o que faltar.",
        matcher: Matcher::PathEnds("appdata\\local\\pnpm\\store"),
    },
    Rule {
        id: "go_build", group: DEV, name: "Cache de compilação do Go",
        what: "Resultados de compilações anteriores de projetos Go.",
        safety: Safety::Seguro, restore: "É recriado na próxima compilação.",
        matcher: Matcher::PathEnds("appdata\\local\\go-build"),
    },
    Rule {
        id: "go_mod", group: DEV, name: "Módulos do Go",
        what: "Bibliotecas Go já baixadas.",
        safety: Safety::Revisar, restore: "O Go baixa de novo com `go mod download`.",
        matcher: Matcher::PathEnds("go\\pkg\\mod"),
    },
    Rule {
        id: "composer", group: DEV, name: "Cache do Composer (PHP)",
        what: "Pacotes PHP já baixados pelo Composer.",
        safety: Safety::Seguro, restore: "O Composer baixa de novo quando precisar.",
        matcher: Matcher::PathEnds("appdata\\local\\composer\\cache"),
    },
    Rule {
        id: "nuget_http", group: DEV, name: "Cache de rede do NuGet",
        what: "Respostas e pacotes em cache do NuGet.",
        safety: Safety::Seguro, restore: "O NuGet recria ao restaurar pacotes.",
        matcher: Matcher::PathEnds("appdata\\local\\nuget\\v3-cache"),
    },
    Rule {
        id: "pub_cache", group: DEV, name: "Cache do Dart/Flutter (pub)",
        what: "Pacotes Dart e Flutter já baixados.",
        safety: Safety::Seguro, restore: "Rode `flutter pub get` nos projetos.",
        matcher: Matcher::PathEnds("appdata\\local\\pub\\cache"),
    },
    Rule {
        id: "android_avd", group: DEV, name: "Emuladores Android (AVD)",
        what: "Discos virtuais dos celulares simulados do Android Studio. Costumam ter vários GB cada.",
        safety: Safety::Revisar, restore: "Crie o emulador de novo no Device Manager do Android Studio. Dados dentro do emulador seriam perdidos.",
        matcher: Matcher::PathEnds(".android\\avd"),
    },
    Rule {
        id: "svelte_kit", group: DEV, name: "Build do SvelteKit (.svelte-kit)",
        what: "Saída de build/cache de um projeto SvelteKit.",
        safety: Safety::Seguro, restore: "Rode `npm run dev` ou `npm run build`.",
        matcher: Matcher::Dir { name: ".svelte-kit", siblings: &["package.json"] },
    },
    Rule {
        id: "angular_cache", group: DEV, name: "Cache do Angular (.angular)",
        what: "Cache de build de um projeto Angular.",
        safety: Safety::Seguro, restore: "É recriado no próximo build.",
        matcher: Matcher::Dir { name: ".angular", siblings: &["angular.json"] },
    },
    Rule {
        id: "pytest_cache", group: DEV, name: "Cache do pytest",
        what: "Resultados de testes anteriores do pytest.",
        safety: Safety::Seguro, restore: "É recriado ao rodar os testes.",
        matcher: Matcher::Dir { name: ".pytest_cache", siblings: &[] },
    },
    Rule {
        id: "mypy_cache", group: DEV, name: "Cache do mypy",
        what: "Cache do verificador de tipos mypy.",
        safety: Safety::Seguro, restore: "É recriado na próxima checagem.",
        matcher: Matcher::Dir { name: ".mypy_cache", siblings: &[] },
    },
    Rule {
        id: "ruff_cache", group: DEV, name: "Cache do Ruff",
        what: "Cache do analisador de código Ruff.",
        safety: Safety::Seguro, restore: "É recriado na próxima análise.",
        matcher: Matcher::Dir { name: ".ruff_cache", siblings: &[] },
    },
    Rule {
        id: "tox", group: DEV, name: "Ambientes do tox (.tox)",
        what: "Ambientes virtuais Python criados pelo tox para os testes.",
        safety: Safety::Seguro, restore: "O tox recria ao rodar de novo.",
        matcher: Matcher::Dir { name: ".tox", siblings: &[] },
    },
    Rule {
        id: "huggingface", group: AI, name: "Modelos de IA baixados (Hugging Face)",
        what: "Modelos de IA que programas Python baixaram. Costumam ocupar dezenas de GB.",
        safety: Safety::Revisar, restore: "Baixados de novo quando um programa pedir, mas pode ser um download muito grande.",
        matcher: Matcher::PathEnds(".cache\\huggingface"),
    },
    Rule {
        id: "ollama", group: AI, name: "Modelos do Ollama",
        what: "Modelos de linguagem baixados pelo Ollama para rodar no seu PC.",
        safety: Safety::Revisar, restore: "Baixe de novo com `ollama pull <modelo>`; modelos grandes levam tempo e internet.",
        matcher: Matcher::PathEnds(".ollama\\models"),
    },
    Rule {
        id: "torch_cache", group: AI, name: "Modelos do PyTorch",
        what: "Modelos pré-treinados que o PyTorch baixou.",
        safety: Safety::Revisar, restore: "Baixados de novo quando o código pedir.",
        matcher: Matcher::PathEnds(".cache\\torch"),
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
        id: "discord_cache", group: APPS, name: "Cache do Discord",
        what: "Imagens e arquivos de conversas guardados para abrir mais rápido. Feche o Discord antes.",
        safety: Safety::Seguro, restore: "O Discord recria enquanto você usa.",
        matcher: Matcher::PathEnds("appdata\\roaming\\discord\\cache"),
    },
    Rule {
        id: "discord_code", group: APPS, name: "Código em cache do Discord",
        what: "Código do aplicativo guardado para o Discord abrir mais rápido. Feche o Discord antes.",
        safety: Safety::Seguro, restore: "O Discord recria ao abrir.",
        matcher: Matcher::PathEnds("appdata\\roaming\\discord\\code cache"),
    },
    Rule {
        id: "slack_cache", group: APPS, name: "Cache do Slack",
        what: "Imagens e arquivos guardados para o Slack abrir mais rápido. Feche o Slack antes.",
        safety: Safety::Seguro, restore: "O Slack recria enquanto você usa.",
        matcher: Matcher::PathEnds("appdata\\roaming\\slack\\cache"),
    },
    Rule {
        id: "teams_cache", group: APPS, name: "Cache do Teams",
        what: "Arquivos guardados para o Microsoft Teams (versão clássica) abrir mais rápido. Feche o Teams antes.",
        safety: Safety::Seguro, restore: "O Teams recria ao abrir.",
        matcher: Matcher::PathEnds("appdata\\roaming\\microsoft\\teams\\cache"),
    },
    Rule {
        id: "spotify_cache", group: APPS, name: "Cache e músicas offline do Spotify",
        what: "Músicas ouvidas recentemente e as baixadas para ouvir offline. Feche o Spotify antes.",
        safety: Safety::Revisar, restore: "O Spotify baixa de novo; as músicas offline precisam ser baixadas outra vez.",
        matcher: Matcher::PathEnds("appdata\\local\\spotify\\storage"),
    },
    Rule {
        id: "steam_htmlcache", group: APPS, name: "Cache da loja da Steam",
        what: "Páginas da loja e da comunidade guardadas pela Steam.",
        safety: Safety::Seguro, restore: "A Steam recria ao abrir.",
        matcher: Matcher::PathEnds("appdata\\local\\steam\\htmlcache"),
    },
    Rule {
        id: "steam_shadercache", group: APPS, name: "Cache de shaders da Steam",
        what: "Shaders já compilados dos seus jogos da Steam, que evitam travadinhas. Apagar não perde jogos nem saves.",
        safety: Safety::Revisar, restore: "A Steam recompila durante o jogo; a primeira execução de cada jogo fica mais lenta.",
        matcher: Matcher::PathEnds("steamapps\\shadercache"),
    },
    Rule {
        id: "adobe_media_cache", group: APPS, name: "Cache de mídia da Adobe",
        what: "Arquivos de áudio e vídeo pré-processados pelo Premiere e After Effects. Podem ocupar muitos GB.",
        safety: Safety::Seguro, restore: "Os programas recriam ao abrir o projeto (a primeira vez demora mais).",
        matcher: Matcher::PathEnds("appdata\\roaming\\adobe\\common\\media cache files"),
    },
    Rule {
        id: "adobe_media_db", group: APPS, name: "Banco de mídia da Adobe",
        what: "Índice dos arquivos de mídia usados pelo Premiere e After Effects.",
        safety: Safety::Seguro, restore: "Os programas recriam ao abrir.",
        matcher: Matcher::PathEnds("appdata\\roaming\\adobe\\common\\media cache"),
    },
    Rule {
        id: "chrome_code_cache", group: CACHE, name: "Código em cache do Chrome",
        what: "Código de sites guardado para abrirem mais rápido. Feche o navegador antes.",
        safety: Safety::Seguro, restore: "O navegador recria enquanto você navega.",
        matcher: Matcher::PathEnds("google\\chrome\\user data\\default\\code cache"),
    },
    Rule {
        id: "chrome_gpu_cache", group: CACHE, name: "Cache gráfico do Chrome",
        what: "Dados gráficos em cache do Chrome. Feche o navegador antes.",
        safety: Safety::Seguro, restore: "O navegador recria ao abrir.",
        matcher: Matcher::PathEnds("google\\chrome\\user data\\default\\gpucache"),
    },
    Rule {
        id: "edge_code_cache", group: CACHE, name: "Código em cache do Edge",
        what: "Código de sites guardado para abrirem mais rápido. Feche o navegador antes.",
        safety: Safety::Seguro, restore: "O navegador recria enquanto você navega.",
        matcher: Matcher::PathEnds("microsoft\\edge\\user data\\default\\code cache"),
    },
    Rule {
        id: "edge_gpu_cache", group: CACHE, name: "Cache gráfico do Edge",
        what: "Dados gráficos em cache do Edge. Feche o navegador antes.",
        safety: Safety::Seguro, restore: "O navegador recria ao abrir.",
        matcher: Matcher::PathEnds("microsoft\\edge\\user data\\default\\gpucache"),
    },
    Rule {
        id: "brave_cache", group: CACHE, name: "Cache do Brave",
        what: "Cópias de páginas e imagens para o Brave abrir sites mais rápido. Feche o navegador antes.",
        safety: Safety::Seguro, restore: "O navegador recria enquanto você navega.",
        matcher: Matcher::PathEnds("bravesoftware\\brave-browser\\user data\\default\\cache"),
    },
    Rule {
        id: "firefox_cache", group: CACHE, name: "Cache do Firefox",
        what: "Cópias de páginas e imagens para o Firefox abrir sites mais rápido. Feche o navegador antes.",
        safety: Safety::Seguro, restore: "O navegador recria enquanto você navega.",
        matcher: Matcher::DirIn { name: "cache2", path_contains: "\\mozilla\\firefox\\" },
    },
    Rule {
        id: "inetcache", group: CACHE, name: "Cache de internet do Windows",
        what: "Arquivos temporários de navegação guardados pelo Windows e por programas que usam a internet.",
        safety: Safety::Seguro, restore: "O Windows recria quando precisar.",
        matcher: Matcher::PathEnds("appdata\\local\\microsoft\\windows\\inetcache"),
    },
    Rule {
        id: "wer_user", group: LOGS, name: "Relatórios de erros do Windows",
        what: "Relatórios de falhas de programas guardados para enviar à Microsoft.",
        safety: Safety::Seguro, restore: "Não precisa.",
        matcher: Matcher::PathEnds("appdata\\local\\microsoft\\windows\\wer"),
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
    Rule {
        id: "windows_bt", group: SYS, name: "Arquivos de atualização do Windows ($WINDOWS.~BT)",
        what: "Restos de uma atualização grande do Windows, mantidos para permitir voltar atrás ou continuar a instalação.",
        safety: Safety::Sistema, restore: "Remova pela Limpeza de Disco → \"Limpar arquivos do sistema\".",
        matcher: Matcher::Dir { name: "$windows.~bt", siblings: &[] },
    },
    Rule {
        id: "windows_ws", group: SYS, name: "Download de atualização do Windows ($WINDOWS.~WS)",
        what: "Arquivos de instalação baixados para atualizar o Windows.",
        safety: Safety::Sistema, restore: "Remova pela Limpeza de Disco → \"Limpar arquivos do sistema\".",
        matcher: Matcher::Dir { name: "$windows.~ws", siblings: &[] },
    },
    Rule {
        id: "docker_disk", group: SYS, name: "Discos virtuais (.vhdx)",
        what: "Um disco inteiro guardado num arquivo. É usado por Docker, WSL (Linux), máquinas virtuais e alguns apps. Apagar o arquivo destrói tudo o que está dentro dele.",
        safety: Safety::Sistema, restore: "Veja pelo caminho qual programa usa o disco e libere espaço por dentro dele. No Docker: `docker system prune -a` e depois compacte o disco.",
        matcher: Matcher::FileExt { exts: &["vhdx"], min_size: 1024 * MB, min_age_days: 0, path_contains: None },
    },
    // ---------- Arquivos ----------
    Rule {
        id: "dmp", group: LOGS, name: "Despejo de memória (.dmp)",
        what: "Normalmente é uma cópia da memória gerada quando algo travou. Atenção: alguns bancos de dados também usam .dmp para cópias de segurança.",
        safety: Safety::Revisar, restore: "Se for um despejo de falha, não precisa. Se for um backup, só restaurando da Lixeira.",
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
    Rule {
        id: "partial_downloads", group: DL, name: "Downloads incompletos",
        what: "Downloads que não terminaram (.crdownload, .part) e estão parados há mais de uma semana.",
        safety: Safety::Revisar, restore: "Baixe de novo pelo site de origem.",
        matcher: Matcher::FileExt { exts: &["crdownload", "part", "partial"], min_size: 1 * MB, min_age_days: 7, path_contains: None },
    },
];
