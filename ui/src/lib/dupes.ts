// Quais cópias o botão "Selecionar as cópias extras" pode marcar sozinho.
// Cópia igual não é o mesmo que cópia sobrando: programas, jogos e projetos costumam precisar
// das duas. Em lote, só entram arquivos pessoais; o resto a pessoa marca um a um, olhando.

const PERSONAL_EXT = new Set([
  'jpg', 'jpeg', 'png', 'gif', 'bmp', 'webp', 'heic', 'tif', 'tiff', 'raw', 'cr2', 'nef',
  'mp4', 'mkv', 'mov', 'avi', 'wmv', 'webm', 'm4v',
  'mp3', 'wav', 'flac', 'm4a', 'ogg', 'aac', 'wma',
  'pdf', 'doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx', 'odt', 'ods', 'txt', 'epub',
  'zip', 'rar', '7z', 'iso', 'exe', 'msi',
]);

const PROTECTED_DIRS = new Set([
  'windows', 'program files', 'program files (x86)', 'programdata', 'appdata',
  'steamapps', 'steam', 'epic games', 'riot games', 'games', 'my games', 'xboxgames',
  'node_modules', 'vendor', 'target', 'assets', 'packages', '.git', '.vscode', '$recycle.bin',
]);

export function canBulkSelect(path: string): boolean {
  const parts = path.toLowerCase().split(/[\\/]/);
  const file = parts.pop() ?? '';
  const dot = file.lastIndexOf('.');
  if (dot < 0 || !PERSONAL_EXT.has(file.slice(dot + 1))) return false;
  if (parts.some((p) => PROTECTED_DIRS.has(p) || p.startsWith('.'))) return false;
  // Instaladores só em Downloads: um .exe em outro lugar costuma ser o próprio programa.
  if (/\.(exe|msi)$/.test(file) && !parts.includes('downloads')) return false;
  return true;
}
