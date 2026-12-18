import { describe as suite, expect, it } from 'vitest';
import { describe, whereIs } from './describe';

suite('describe', () => {
  it('mostra o programa, não o fabricante', () => {
    expect(whereIs('C:\\Users\\a\\AppData\\Local\\Microsoft\\Edge\\Cache')).toContain('Edge');
    expect(whereIs('C:\\Users\\a\\AppData\\Local\\Google\\Chrome\\x')).toContain('Chrome');
  });
  it('diferencia Temp do usuário e do Windows', () => {
    expect(whereIs('C:\\Users\\a\\AppData\\Local\\Temp\\x.tmp')).toContain('seu usuário');
    expect(whereIs('C:\\Windows\\Temp\\x.tmp')).toContain('do Windows');
  });
  it('explica um arquivo pela extensão', () => {
    const d = describe('C:\\Users\\a\\Downloads\\win.iso', { isDir: false, category: 'archive' });
    expect(d.sub).toContain('Imagem de disco');
    expect(d.sub).toContain('Downloads');
  });
});
