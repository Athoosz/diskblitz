import { describe, expect, it } from 'vitest';
import { zoneOf } from './folders';
import { setInstalled } from './installed';

describe('zoneOf', () => {
  it('trava o que é do Windows e dos programas', () => {
    for (const p of ['C:\\Windows', 'C:\\$WINDOWS.~BT', 'C:\\Windows\\System32\\a.dll', 'C:\\Program Files (x86)', 'C:\\Program Files\\App',
      'C:\\pagefile.sys', 'C:\\Users', 'C:\\Users\\ana', 'C:\\Users\\ana\\Documents', 'C:\\Users\\ana\\AppData'])
      expect(zoneOf(p)?.locked, p).toBe(true);
  });
  it('deixa escolher o que o backend aceita, avisando quando é preciso', () => {
    expect(zoneOf('C:\\Users\\ana\\Videos\\a.mp4')).toMatchObject({ locked: false, warn: '' });
    expect(zoneOf('C:\\Users\\ana\\AppData\\Roaming\\App')).toMatchObject({ locked: false, warn: 'cuidado' });
    expect(zoneOf('C:\\Riot Games')).toMatchObject({ kind: 'jogos', locked: false });
    expect(zoneOf('C:\\Windows\\Temp\\x.tmp')?.locked).toBe(false);
    expect(zoneOf('C:\\Git')).toBeNull();
  });
  it('jogo da Steam dentro de Program Files: trava com o aviso certo; em outro disco, não', () => {
    expect(zoneOf('C:\\Program Files (x86)\\Steam\\steamapps\\common\\Jogo')).toMatchObject({ locked: true, kind: 'jogos', warn: 'desinstale pelo Steam' });
    expect(zoneOf('D:\\SteamLibrary\\steamapps\\common\\Jogo')?.locked).toBe(false);
  });
  it('programa registrado pelo Windows vira "parte do programa", com o nome real', () => {
    setInstalled([{ name: 'Minha Ferramenta', location: 'D:\\Apps\\Ferramenta', size: 0 }]);
    expect(zoneOf('D:\\Apps\\Ferramenta')).toMatchObject({ locked: true, warn: 'programa instalado' });
    expect(zoneOf('D:\\Apps\\Ferramenta\\lib\\a.dll')?.advice).toContain('Minha Ferramenta');
    expect(zoneOf('D:\\Outra')).toBeNull();
    setInstalled([]);
  });
});
