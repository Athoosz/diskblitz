// Transforma um caminho técnico num nome que uma pessoa leiga reconhece.
// Ex.: "C:\Users\ana\AppData\Local\NVIDIA\DXCache" → "Cache de shaders da NVIDIA · Dados do programa «NVIDIA»".
import { CATEGORY_LABEL } from './catalog';
import { programAt } from './installed';
import type { JunkHit } from './types';

/** Regras de lixo que pertencem a um projeto (a pasta-mãe é o nome do projeto). */
const PROJECT_RULES = new Set([
  'node_modules', 'rust_target', 'unity_library', 'dotnet_obj', 'dotnet_bin',
  'pycache', 'next', 'nuxt', 'js_dist', 'venv',
]);

const EXT_DESC: Record<string, string> = {
  iso: 'Imagem de disco (cópia de um DVD ou instalador)', img: 'Imagem de disco', vhd: 'Disco virtual', vhdx: 'Disco virtual',
  exe: 'Programa ou instalador', msi: 'Instalador de programa', msix: 'Instalador de programa', dll: 'Peça de um programa',
  zip: 'Arquivo compactado (zip)', rar: 'Arquivo compactado (rar)', '7z': 'Arquivo compactado (7z)',
  log: 'Registro de eventos de um programa (log)', tmp: 'Arquivo temporário', dmp: 'Relatório de falha de um programa',
  bak: 'Cópia de segurança', old: 'Versão antiga de um arquivo', sys: 'Arquivo do sistema',
  mp4: 'Vídeo', mkv: 'Vídeo', avi: 'Vídeo', mov: 'Vídeo', wmv: 'Vídeo', webm: 'Vídeo',
  mp3: 'Música', wav: 'Áudio', flac: 'Música', m4a: 'Áudio',
  jpg: 'Foto', jpeg: 'Foto', png: 'Imagem', gif: 'Imagem animada', heic: 'Foto', webp: 'Imagem',
  psd: 'Projeto do Photoshop', ai: 'Projeto do Illustrator',
  pdf: 'Documento PDF', docx: 'Documento do Word', doc: 'Documento do Word',
  xlsx: 'Planilha do Excel', xls: 'Planilha do Excel', pptx: 'Apresentação do PowerPoint',
  txt: 'Arquivo de texto', csv: 'Tabela de dados (csv)',
  pak: 'Pacote de dados de um jogo', unity3d: 'Dados de um jogo Unity', bundle: 'Pacote de dados de um jogo',
  vpk: 'Pacote de dados de um jogo', blend: 'Projeto do Blender', fbx: 'Modelo 3D', obj: 'Modelo 3D',
  pdb: 'Informação de depuração de um programa', db: 'Banco de dados', sqlite: 'Banco de dados', json: 'Arquivo de dados',
};

const VENDORS = /^(microsoft|google|mozilla|jetbrains|adobe)$/i;

/** Onde o arquivo mora, em português simples. A primeira regra que casar vence. */
const WHERE: [RegExp, (m: RegExpMatchArray) => string][] = [
  [/\\steamapps\\common\\([^\\]+)/i, (m) => `Jogo «${m[1]}» (Steam)`],
  [/\\epic games\\([^\\]+)/i, (m) => `Jogo «${m[1]}» (Epic Games)`],
  [/\\appdata\\local\\programs\\([^\\]+)/i, (m) => `Programa instalado «${m[1]}»`],
  [/\\appdata\\local\\temp(\\|$)/i, () => 'Pasta de temporários do seu usuário'],
  [/\\appdata\\local\\packages\\([^\\]+)/i, (m) => `App da Microsoft Store «${m[1].split('_')[0]}»`],
  // Greedy (^.*): vale o ÚLTIMO "AppData" do caminho (perfis aninhados). Pastas de fabricante
  // (Microsoft\Edge, Google\Chrome) mostram o programa, não o fabricante.
  [/^.*\\appdata\\(?:local|roaming)\\([^\\]+)(?:\\([^\\]+))?/i, (m) =>
    `Dados do programa «${VENDORS.test(m[1]) && m[2] ? m[2] : m[1]}»`],
  [/\\program files(?: \(x86\))?\\([^\\]+)/i, (m) => `Programa instalado «${m[1]}»`],
  [/\\programdata\\([^\\]+)/i, (m) => `Dados compartilhados do programa «${m[1]}»`],
  [/\\windows\\temp(\\|$)/i, () => 'Pasta de temporários do Windows'],
  [/\\windows\\/i, () => 'Sistema Windows'],
  [/\\downloads(\\|$)/i, () => 'Baixado da internet (Downloads)'],
  [/\\onedrive(\\|$)/i, () => 'OneDrive'],
  [/\\(documents|documentos)(\\|$)/i, () => 'Seus documentos'],
  [/\\(desktop|área de trabalho)(\\|$)/i, () => 'Área de trabalho'],
  [/\\(pictures|imagens)(\\|$)/i, () => 'Suas fotos e imagens'],
  [/\\(videos|vídeos)(\\|$)/i, () => 'Seus vídeos'],
  [/\\(music|músicas)(\\|$)/i, () => 'Suas músicas'],
];

export function whereIs(path: string): string {
  for (const [re, fn] of WHERE) {
    const m = path.match(re);
    if (m) return fn(m);
  }
  // Sem regra por pasta: usa o programa instalado que o Windows registrou para este caminho.
  const prog = programAt(path);
  return prog ? `Programa instalado «${prog.name}»` : '';
}

export interface Described { name: string; title: string; sub: string }

export function describe(
  path: string,
  opts: { isDir?: boolean; category?: string; junk?: JunkHit } = {},
): Described {
  const parts = path.split('\\');
  const name = parts[parts.length - 1];
  const where = whereIs(path);
  const { junk } = opts;
  const isDir = opts.isDir ?? junk?.is_dir ?? false;
  let title: string, kind: string;
  if (junk?.is_dir) {
    const project = PROJECT_RULES.has(junk.rule_id) ? parts[parts.length - 2] : '';
    title = project ? `${junk.rule_name} — projeto «${project}»` : junk.rule_name;
    kind = 'Pasta';
  } else if (isDir || opts.category === 'folder') {
    title = name;
    kind = 'Pasta';
  } else {
    const ext = name.includes('.') ? name.split('.').pop()!.toLowerCase() : '';
    title = name;
    const cat = opts.category as keyof typeof CATEGORY_LABEL | undefined;
    kind = EXT_DESC[ext] || (cat && cat !== 'other' && CATEGORY_LABEL[cat] ? CATEGORY_LABEL[cat] : ext ? `Arquivo .${ext}` : 'Arquivo');
  }
  return { name, title, sub: [kind, where].filter(Boolean).join(' · ') };
}
