import { describe, expect, it } from 'vitest';
import { canBulkSelect } from './dupes';

describe('canBulkSelect', () => {
  it('aceita arquivos pessoais', () => {
    expect(canBulkSelect('C:\\Users\\ana\\Pictures\\ferias.jpg')).toBe(true);
    expect(canBulkSelect('D:\\Backup\\contrato.PDF')).toBe(true);
    expect(canBulkSelect('C:\\Users\\ana\\Downloads\\setup.exe')).toBe(true);
  });

  it('nunca marca sozinho o que é de programa, jogo ou projeto', () => {
    for (const p of [
      'C:\\Program Files\\App\\logo.png',
      'D:\\SteamLibrary\\steamapps\\common\\X\\intro.mp4',
      'C:\\Users\\ana\\AppData\\Local\\X\\foto.jpg',
      'C:\\proj\\node_modules\\a\\readme.txt',
      'C:\\jogo\\Assets\\textura.png',
      'C:\\Users\\ana\\Documents\\lib.dll',
      'C:\\Users\\ana\\Documents\\app\\tool.exe',
      'C:\\Users\\ana\\.config\\notas.txt',
      'C:\\Users\\ana\\Documents\\sem_extensao',
    ]) expect(canBulkSelect(p), p).toBe(false);
  });
});
