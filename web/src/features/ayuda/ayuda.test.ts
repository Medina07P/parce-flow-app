import { expect, test } from 'vitest';
import { buscar } from './buscar';
import { porId, TEMAS } from './temas';

const titulos = (publico: keyof typeof TEMAS) => TEMAS[publico].map((t) => t.titulo);

test('cada público tiene sus temas', () => {
  expect(titulos('dueno')).toContain('Caja');
  expect(titulos('barbero')).toContain('Mi caja');
  expect(titulos('barbero')).not.toContain('Caja');
  expect(titulos('cliente')).toContain('Reservar');
  expect(titulos('cliente')).not.toContain('Clientes');
});

test('una dirección es de una sola respuesta', () => {
  const vistas = new Map<string, unknown>();
  for (const temas of Object.values(TEMAS))
    for (const r of temas.flatMap((t) => t.respuestas)) {
      expect(r.id).toMatch(/^[a-z0-9-]+$/);
      expect(vistas.get(r.id) ?? r).toBe(r);
      vistas.set(r.id, r);
      expect(porId(r.id)).toBe(r);
    }
});

test('busca sin tildes ni mayúsculas, en la pregunta y en los pasos', () => {
  const ids = (texto: string) =>
    buscar(TEMAS.dueno, texto).flatMap((t) => t.respuestas.map((r) => r.id));
  expect(ids('FIDELIDÁD')).toContain('programa-de-fidelidad');
  expect(ids('comision')).toContain('encender-caja');
  expect(ids('zzzz')).toEqual([]);
  expect(buscar(TEMAS.dueno, '  ')).toBe(TEMAS.dueno);
});
