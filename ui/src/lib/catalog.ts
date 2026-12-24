// Textos e cores fixos da interface (categorias, selos de segurança).
import type { Category, Safety } from './types';

export const CATEGORY_LABEL: Record<Category, string> = {
  folder: 'Pasta', video: 'Vídeo', image: 'Imagem', audio: 'Áudio', doc: 'Documento',
  archive: 'Compactado', app: 'Programa', code: 'Código/build', game: 'Jogo', other: 'Outro',
};

/** Classe Tailwind de fundo por categoria (precisa estar escrita por extenso para o Tailwind gerar). */
export const CATEGORY_BG: Record<Category, string> = {
  folder: 'bg-c-folder', video: 'bg-c-video', image: 'bg-c-image', audio: 'bg-c-audio', doc: 'bg-c-doc',
  archive: 'bg-c-archive', app: 'bg-c-app', code: 'bg-c-code', game: 'bg-c-game', other: 'bg-c-other',
};

export const catBg = (c: string) => CATEGORY_BG[c as Category] ?? CATEGORY_BG.other;

export const SAFETY: Record<Safety, { label: string; hint: string; cls: string }> = {
  seguro: { label: 'Seguro', hint: 'Nada se perde e recriar não custa nada perceptível.', cls: 'bg-accent/15 text-emerald-300' },
  revisar: { label: 'Revisar', hint: 'Olhe antes: recriar tem custo (tempo, internet) ou pode haver algo que você queira.', cls: 'bg-warn/15 text-yellow-200' },
  sistema: { label: 'Sistema', hint: 'Do Windows: use a ferramenta indicada, não apague manualmente.', cls: 'bg-slate-400/15 text-slate-300' },
};
