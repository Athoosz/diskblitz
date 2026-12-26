import { programAt } from './installed';

// O que é cada pasta importante e se dá para mexer nela.
// `locked` espelha as recusas do backend (src-tauri/src/safety.rs): a interface não oferece
// o que o DiskBlitz se recusaria a mover.

export type Kind = 'sistema' | 'programas' | 'jogos' | 'pessoal' | 'dados';

export const KIND: Record<Kind, { label: string; bg: string }> = {
  sistema: { label: 'Windows e sistema', bg: 'bg-k-sistema' },
  programas: { label: 'Programas', bg: 'bg-c-app' },
  jogos: { label: 'Jogos', bg: 'bg-c-game' },
  pessoal: { label: 'Seus arquivos', bg: 'bg-c-doc' },
  dados: { label: 'Dados de programas', bg: 'bg-c-audio' },
};

export interface Zone {
  kind: Kind;
  /** Selo curto mostrado ao lado do nome ('' = não precisa de aviso). */
  warn: string;
  advice: string;
  locked: boolean;
}

const zone = (kind: Kind, warn: string, advice: string, locked = false): Zone => ({ kind, warn, advice, locked });

const RULES: [RegExp, Zone][] = [
  [/\\(pagefile|swapfile)\.sys$/, zone('sistema', 'não apague', 'Memória auxiliar do Windows. Ele mesmo controla o tamanho.', true)],
  [/\\hiberfil\.sys$/, zone('sistema', 'não apague', 'Arquivo da hibernação. Para liberar, rode “powercfg /h off” como administrador.', true)],
  [/\\(bootmgr|ntldr)$|\\(boot|recovery|system volume information|\$recycle\.bin|windows\.old)(\\|$)/,
    zone('sistema', 'não apague', 'Parte do Windows (inicialização, recuperação ou Lixeira). Use a Limpeza de Disco do Windows.', true)],
  [/^[a-z]:\\windows\\temp\\./, zone('sistema', '', 'Temporários do Windows.')],
  [/^[a-z]:\\windows(\\|$)/, zone('sistema', 'não apague', 'É o próprio Windows. Apagar qualquer parte pode impedir o computador de ligar.', true)],
  [/\\\$windows\.~(bt|ws)(\\|$)/,
    zone('sistema', 'não apague aqui', 'Sobra de atualização do Windows. Para liberar, use a Limpeza de Disco (arquivos do sistema).', true)],
  [/^[a-z]:\\program files( \(x86\))?\\.*\\steamapps(\\|$)/,
    zone('jogos', 'desinstale pelo Steam', 'Jogo instalado em Program Files. O DiskBlitz não apaga essa pasta: desinstale pelo Steam.', true)],
  [/\\(steamlibrary|steamapps|riot games|epic games|xboxgames|gog games)(\\|$)/,
    zone('jogos', 'desinstale pelo launcher', 'Jogos instalados. Para liberar espaço, desinstale pela Steam, Riot, Epic etc.')],
  [/\\program files( \(x86\))?(\\|$)/,
    zone('programas', 'não apague', 'Programas instalados. Para remover, use Configurações do Windows > Aplicativos.', true)],
  [/^[a-z]:\\programdata\\microsoft(\\|$)/, zone('sistema', 'não apague', 'Dados do Windows e de produtos Microsoft.', true)],
  [/^[a-z]:\\programdata$/, zone('dados', 'não apague', 'Dados compartilhados dos programas. Entre e olhe um por um.', true)],
  [/^[a-z]:\\programdata\\/, zone('dados', 'cuidado', 'Dados de um programa. Apagar pode fazer o programa parar de funcionar.')],
  [/^[a-z]:\\users$/, zone('pessoal', 'não apague', 'As contas deste computador, com os arquivos de cada pessoa.', true)],
  [/^[a-z]:\\users\\[^\\]+$/, zone('pessoal', 'não apague', 'A sua conta inteira. Entre e escolha arquivos específicos.', true)],
  [/^[a-z]:\\users\\[^\\]+\\(appdata(\\(local|roaming|locallow))?|\.cargo|\.rustup)$/,
    zone('dados', 'não apague', 'Configurações e dados dos seus programas. Entre e olhe um por um.', true)],
  [/^[a-z]:\\users\\[^\\]+\\appdata\\local\\temp\\/, zone('dados', '', 'Temporários: costumam poder ser apagados.')],
  [/\\appdata\\/, zone('dados', 'cuidado', 'Dados de um programa: logins, configurações ou projetos podem estar aqui.')],
  [/^[a-z]:\\users\\[^\\]+\\(desktop|documents|downloads|pictures|videos|music|onedrive)$/,
    zone('pessoal', 'não apague', 'Pasta pessoal do Windows. Entre e escolha o que não quer mais.', true)],
];

const USER_FILE = zone('pessoal', '', 'Arquivo seu: apague se reconhecer e não quiser mais.');

export function zoneOf(path: string): Zone | null {
  const p = path.toLowerCase().replace(/(?<=.{3})\\+$/, '');
  const hit = RULES.find(([re]) => re.test(p))?.[1];
  if (hit) return hit;
  // Sem regra por pasta: se o Windows registrou um programa nesta pasta, é parte dele.
  const prog = programAt(path);
  if (prog) {
    return zone('programas', 'programa instalado', `Parte do programa «${prog.name}». Para remover, desinstale em Configurações > Aplicativos.`, true);
  }
  return /^[a-z]:\\users\\[^\\]+\\/.test(p) ? USER_FILE : null;
}
