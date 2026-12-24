# Arquitetura do DiskBlitz

DiskBlitz é um app de desktop (Windows) com **núcleo em Rust** e **interface em Svelte**, ligados
pelo [Tauri 2](https://tauri.app). A regra de ouro: **o Rust decide e executa; a interface só mostra
e pede**. Nada de segurança depende do front-end.

```
┌──────────────────────────── Janela (WebView2) ────────────────────────────┐
│  ui/  Svelte 5 + TypeScript + Tailwind v4 + Bits UI                       │
│  telas → recursos (abas) → componentes → estado → api.ts                   │
└───────────────▲───────────────────────────────────────────┬───────────────┘
                │ eventos (scan-progress, dupes-progress)   │ comandos (invoke)
┌───────────────┴───────────────────────────────────────────▼───────────────┐
│  src-tauri/  Rust                                                         │
│  commands ─► scan · analysis · dupes · rules · safety                     │
└────────────────────────────────────────────────────────────────────────────┘
```

## Princípios

1. **Segurança em camadas.** A interface pede confirmação, mas quem recusa de verdade é
   `safety.rs`. Só existe um jeito de remover: `trash::delete` → **Lixeira** (nunca apaga de vez).
2. **Dados na ponte, não a árvore.** O disco inteiro fica no Rust (arena de nós). A interface recebe só
   o pedaço que mostra (uma pasta, uma lista).
3. **Regras são dados.** O "lixo conhecido" mora em um catálogo (`rules/catalog.rs`); a lógica de
   decisão é genérica e testada separadamente.
4. **Uma responsabilidade por arquivo.** Arquivos pequenos, com nomes que dizem o que fazem; testes
   ao lado do código.
5. **Texto do disco nunca vira HTML.** Svelte escapa tudo; não há `{@html}` com dados de arquivos.

## Backend (`src-tauri/src`)

| Módulo | Responsabilidade |
|---|---|
| `main.rs` | Inicia o Tauri, registra plugins, estado e comandos. Nenhuma regra de negócio. |
| `scan/` | Varredura do disco → árvore compacta. |
| `scan/tree.rs` | `Node`, `Tree`, `flags`: arena (`Vec<Node>`), caminhos reconstruídos pelos pais, remoção que ajusta os ancestrais. |
| `scan/walker.rs` | Percurso paralelo (`read_dir` + rayon) que devolve nós "crus" e conta progresso em atômicos. |
| `scan/mod.rs` | `scan()`: orquestra o percurso, reporta progresso a cada ~120 ms, achata em arena e soma os totais. |
| `rules/` | Base de conhecimento de lixo. |
| `rules/catalog.rs` | **Só dados**: a lista `RULES` (o que é, segurança, como recuperar, como reconhecer). |
| `rules/policy.rs` | Avisos de "decisão sua" (`caution`) e o que **nunca** é lixo (`is_never_junk`). |
| `rules/mod.rs` | Tipos (`Rule`, `Matcher`, `Safety`) e o casamento por nome, irmãos e caminho. |
| `analysis/` | Análises sobre a árvore pronta. |
| `analysis/junk.rs` | Aplica as regras com contexto; rebaixa para "Sistema" o que está em pastas do Windows/programas. |
| `analysis/forgotten.rs` | Arquivos e pastas inteiras sem modificação há muito tempo. |
| `analysis/overview.rs` | Totais por tipo e maiores arquivos. |
| `analysis/category.rs` | Tipo (cor/rótulo) por extensão. |
| `dupes.rs` | Duplicatas em 3 etapas: tamanho → hash BLAKE3 dos 64 KB iniciais → hash do arquivo todo. |
| `safety.rs` | `check_deletable`: recusa raiz, discos, Windows, Arquivos de Programas, pastas base do usuário etc. |
| `trasher.rs` | Mover para a Lixeira. Pasta comum é tudo ou nada; só caches reconhecidos (`rules::allows_partial`) e temporários são limpos item a item, pulando o que está em uso. `Temp` nunca é movida inteira, só o conteúdo. |
| `history.rs` | Histórico do que já foi liberado (`history.json` na pasta de dados do app). Guarda só data, bytes e quantidade, nunca caminhos. |
| `commands/` | A ponte. Cada arquivo = uma área da interface. |
| `commands/mod.rs` | `AppState` (árvore, cancelamento, "ocupado") e `BusyGuard` (uma operação pesada por vez). |
| `commands/places.rs` | Discos e atalhos da tela inicial. |
| `commands/scan.rs` | `scan` e `cancel`. Emite `scan-progress`. |
| `commands/explore.rs` | `children`: listagem de uma pasta (limite de itens + "resto"). |
| `commands/analyze.rs` | `overview`, `junk`, `forgotten`, `duplicates` (emite `dupes-progress`). |
| `commands/actions.rs` | `move_to_trash` (valida → Lixeira → atualiza a árvore) e `reveal`. |

Dependências entre módulos (setas = "usa"):

```
commands ──► analysis ──► rules, safety, scan
        ├──► dupes ─────► scan
        ├──► safety
        └──► scan
```

`scan` e `rules` não dependem de nada do projeto. `commands` é o único que conhece o Tauri.

### Fluxo de uma limpeza

1. `scan` percorre o disco e guarda a árvore em `AppState`.
2. A interface pede `junk`/`forgotten`/`duplicates`; o Rust responde com listas curtas (ids + textos).
3. A pessoa marca itens → modal de revisão (com aviso extra quando há `caution`).
4. `move_to_trash(ids)`: descarta descendentes de itens já escolhidos, passa cada caminho por
   `safety::check_deletable`, move um a um para a Lixeira (falha de um não impede os outros) e só então
   atualiza a árvore em memória.

## Interface (`ui/src`)

Dependências sempre descem: **screens → features → components → lib**. Nada em `lib/` importa componentes.

| Pasta | Conteúdo |
|---|---|
| `main.ts`, `App.svelte` | Entrada e moldura (topo, tela atual, diálogos). |
| `screens/` | Telas inteiras: `Home` (escolher disco), `Scanning` (progresso), `Results` (cartões + abas). |
| `features/` | Uma pasta por aba: `explore/` (treemap + lista), `junk/`, `dupes/`, `forgotten/`, `types/`. |
| `components/` | Peças reutilizáveis sem regra de negócio: `Tag`, `Card`, `Who`, `ItemRow`, `ItemList`, `SelectionBar`, `TrashDialog`, `Toast`, `Spinner`. |
| `lib/api.ts` | **Única** porta para o Rust (`invoke`/`listen`/diálogo de pasta), tipada. |
| `lib/types.ts` | Formatos que o Rust devolve. Mantenha em sincronia com `commands/` e `analysis/`. |
| `lib/state/` | Estado global com runes do Svelte 5: `session` (análise atual), `selection` (itens marcados), `trash` (fluxo de revisão), `toast`. |
| `lib/describe.ts` | Traduz caminho técnico em nome legível ("Cache do Chrome", "Jogo «X» (Steam)"). |
| `lib/format/` | Bytes, datas relativas, duração, porcentagem. |
| `lib/treemap.ts` | Algoritmo *squarified treemap*. |
| `lib/catalog.ts` | Rótulos e cores de categorias e dos selos de segurança. |

### Por que estas bibliotecas

| Escolha | Motivo |
|---|---|
| **Svelte 5** | Compila para JS mínimo (sem runtime pesado): bundle de ~50 KB gzip, ideal para um app "leve". Runes (`$state`, `$derived`) dão estado reativo simples. |
| **Tailwind CSS v4** | Estilo consistente via tokens (`@theme` em `app.css`), sem CSS solto por componente; só o que é usado vai para o pacote. |
| **Bits UI** | Primitivas acessíveis sem estilo (aqui: `Dialog` com foco preso, `Esc`, leitor de tela). Mantém o visual nosso. |
| **Vite** | Build rápido; o Tauri aponta para `ui/dist`. |
| **Vitest** | Testes da lógica pura (`format`, `describe`, `treemap`). |

## Testes

| Camada | Como rodar |
|---|---|
| Rust (núcleo, regras, segurança) | `cargo test --manifest-path src-tauri/Cargo.toml` |
| Interface (lógica pura + tipos Svelte) | `npm --prefix ui test` e `npm --prefix ui run check` |
| Tudo | `npm run check` |
| Benchmark em pasta real (só leitura) | `$env:DISKBLITZ_SCAN="C:\Users\voce"; cargo test --release real -- --ignored --nocapture` |

## Como estender

- **Nova regra de lixo**: acrescente um `Rule` em `rules/catalog.rs` (+ teste em `rules/mod.rs`). Se apagar
  for uma escolha da pessoa, registre o aviso em `rules/policy.rs::caution`. Se algo parecer lixo mas
  não for, inclua em `NEVER_JUNK`.
- **Nova aba**: crie `ui/src/features/<nome>/<Nome>.svelte`, o comando em `commands/`, o tipo em
  `lib/types.ts`, o método em `lib/api.ts` e registre a aba em `screens/Results.svelte`.
- **Novo comando Rust**: função `#[tauri::command]` no arquivo da área, listada em `main.rs`
  (`commands::<área>::<nome>`).
- **Nova regra de proteção**: `safety.rs` (e um teste que prove a recusa).

## Decisões que não mudam sem discussão

- Remover = Lixeira, sempre. Sem exclusão permanente, sem "esvaziar lixeira".
- Links simbólicos e junctions não são seguidos.
- Arquivos só-na-nuvem (OneDrive) contam como 0 byte local.
- Caches de shaders de jogos são **Revisar** (decisão da pessoa), nunca **Seguro**.
