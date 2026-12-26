<p align="center">
  <img src="assets/logo.png" alt="DiskBlitz" width="120" />
</p>

<h1 align="center">DiskBlitz</h1>

<p align="center">
  Descubra o que está ocupando espaço no seu PC, entenda o que é cada coisa<br />
  e libere espaço com segurança. <b>Rápido, leve e feito para qualquer pessoa usar.</b>
</p>

<p align="center">
  <img alt="Windows 10/11" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?logo=windows&logoColor=white" />
  <img alt="Rust" src="https://img.shields.io/badge/Rust-Tauri%202-DEA584?logo=rust&logoColor=black" />
  <img alt="Svelte 5" src="https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white" />
  <img alt="Nada é apagado de vez" src="https://img.shields.io/badge/seguran%C3%A7a-s%C3%B3%20Lixeira-10B981" />
</p>

---

## Por que o DiskBlitz

Programas que mostram "o que ocupa espaço" costumam jogar uma lista de pastas técnicas na sua frente.
O DiskBlitz faz o caminho inverso: **explica em português** o que cada item é, avisa o que é seguro
apagar e **nunca apaga nada de vez**.

| | |
|---|---|
| ⚡ **Rápido** | Varredura paralela em Rust: um disco inteiro em segundos ou poucos minutos, sem pesar no sistema. |
| 🪶 **Leve** | Instalador de ~1,5 MB. Usa o WebView2 que já vem no Windows, sem navegador embutido. |
| 🧠 **Entende o que encontra** | Reconhece lixo conhecido e diz *o que é*, *se é seguro* e *como recuperar*. |
| ♻️ **Seguro** | Tudo vai para a **Lixeira do Windows** e pode ser restaurado. Arquivos de sistema são protegidos. |

## O que ele faz

- **Explorar**: mapa visual (treemap) clicável e lista ordenada, com navegação por pastas e "Mostrar no Explorer".
- **Lixo conhecido** (mais de 70 regras): dependências e builds de projetos (`node_modules`, `target`, `Library` do Unity,
  `bin/obj`, Maven, Go, Yarn, pnpm, Flutter), modelos de IA (Hugging Face, Ollama), caches de apps e jogos (Discord, Slack,
  Spotify, Steam, Adobe), de navegadores e de shaders, temporários, crash dumps, downloads incompletos e instaladores antigos.
  Cada item traz um selo de segurança (**Seguro**, **Revisar** ou **Sistema**).
- **Duplicatas**: compara por conteúdo (tamanho, início do arquivo e hash BLAKE3 do arquivo inteiro), não pelo nome.
- **Esquecidos**: arquivos e pastas que não mudam há meses.
- **Histórico**: a tela inicial mostra quanto você já liberou no total.
- **Por tipo**: quanto ocupam vídeos, imagens, jogos, documentos e outros, com os maiores arquivos de cada tipo.
- **Filtros**: busca por nome, tamanho e ordem nas listas, e botão para abrir a pasta no Explorer.

### Segurança em primeiro lugar

- **Só vai para a Lixeira.** Nada é excluído de forma permanente.
- **Você revisa antes.** Toda limpeza mostra a lista e pede confirmação.
- **Decisões que são suas** (como o cache de shaders de jogos) exigem um "entendi" explícito.
- **Arquivos em uso são pulados.** Em caches e temporários, o que estiver aberto fica onde está e o resto é limpo. Pastas comuns (projetos, jogos, documentos) vão inteiras ou não vão.
- **O núcleo recusa caminhos de sistema** (Windows, Arquivos de Programas, raiz do disco, pastas pessoais),
  mesmo que a interface peça.
- Links simbólicos e junctions não são seguidos. Arquivos da nuvem ainda não baixados contam como 0 bytes.

## Como o DiskBlitz reconhece o que é cada coisa

O DiskBlitz **não tem uma lista dos programas instalados** no seu PC e não abre os arquivos para descobrir o que são.
Ele lê só o **caminho, o nome, o tamanho e a data** e compara com regras fixas. (A única exceção é a busca de
duplicatas, que compara o conteúdo.)

**1. Onde a coisa está** ([`ui/src/lib/folders.ts`](ui/src/lib/folders.ts))

| Onde está | O que o app diz |
|---|---|
| `Windows`, `pagefile.sys`, `hiberfil.sys` | **não apague** (não dá para marcar) |
| `Program Files` | **não apague**: desinstale em Configurações > Aplicativos |
| `steamapps`, `Riot Games`, `Epic Games`, `XboxGames`, `GOG Games` | **desinstale pelo launcher** |
| `AppData`, `ProgramData` | **cuidado** ou **não apague**: dados dos programas |
| Documentos, Downloads, Vídeos e afins | a pasta não pode ser marcada; os arquivos dentro são escolha sua |

**2. O nome do programa, quando aparece** ([`ui/src/lib/describe.ts`](ui/src/lib/describe.ts))

O nome vem da própria pasta. `...\steamapps\common\MarvelRivals` vira "Jogo «MarvelRivals» (Steam)";
`...\AppData\Local\Discord` vira "Dados do programa «Discord»".

**3. O que é lixo** ([`src-tauri/src/rules/catalog.rs`](src-tauri/src/rules/catalog.rs))

Mais de 70 regras, várias olhando o contexto: uma pasta `target` só conta se houver um `Cargo.toml` ao lado.

> **Sem aviso não quer dizer seguro.** Um programa ou jogo instalado em uma pasta própria (como `C:\flutter`
> ou `D:\Jogos`) não é reconhecido. Se você não sabe o que é, não apague; se for um programa, desinstale.

## Instalação

**[⬇️ Baixar a versão mais recente](https://github.com/Athoosz/diskblitz/releases/latest)** e escolher um dos arquivos:

- `DiskBlitz.exe`: versão portátil, é só dar dois cliques.
- `DiskBlitz_x.y.z_x64-setup.exe`: instalador, que cria o atalho no menu Iniciar.

> O programa ainda **não é assinado digitalmente**, então o Windows pode mostrar o aviso
> "O Windows protegeu o seu computador". Clique em **Mais informações → Executar assim mesmo**.

## Desenvolvimento

### Requisitos

- Windows 10/11 com WebView2 (já incluído nas versões atuais)
- [Rust](https://rustup.rs) (toolchain MSVC) e Build Tools do Visual Studio
- [Node.js](https://nodejs.org) 20 ou mais novo

### Rodar

```powershell
npm run setup   # instala as dependências (raiz e ui/), uma vez
npm run dev     # abre o app em modo desenvolvimento
```

A primeira execução compila o Rust e demora alguns minutos; as seguintes são rápidas.

### Gerar o instalador

```powershell
npm run build   # gera o .exe em src-tauri\target\release\bundle\nsis
```

### Testar

```powershell
npm run check   # checagem de tipos da interface + testes da interface + testes do Rust
```

## Estrutura

```
src-tauri/   núcleo em Rust: varredura, regras, análises, segurança, comandos
ui/          interface em Svelte 5 + TypeScript + Tailwind v4
assets/      logo
docs/        documentação (arquitetura e decisões)
tools/       utilitários (gerador de ícones, inicializador do Tauri/Cargo)
```

A arquitetura em camadas, as regras de dependência entre módulos e as decisões fixas do projeto estão em
**[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)**.

## Contribuindo

A contribuição mais simples é **ensinar o DiskBlitz a reconhecer um novo tipo de lixo**:

1. Acrescente uma `Rule` em [`src-tauri/src/rules/catalog.rs`](src-tauri/src/rules/catalog.rs) com o que é, o nível de
   segurança, como recuperar e como reconhecer (de preferência usando o contexto, como arquivos vizinhos).
2. Escreva um teste que prove que a regra acerta o que deve e não pega o que não deve.
3. Rode `npm run check`.

O passo a passo completo está na seção "Como estender" da arquitetura.
Dúvidas e ideias são bem-vindas nas *issues*.

## Licença

Ainda não definida. Até que uma licença seja adicionada, todos os direitos permanecem reservados ao autor.
