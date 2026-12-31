import { expect, test } from 'vitest';
import { coloresDeFondo, contraste } from './fondo';
import { PALETAS } from './paletas';

const NIVELES = ['00', '33', '66', '76', '99', 'cc', 'ff'];
const FONDOS = NIVELES.flatMap((r) => NIVELES.flatMap((g) => NIVELES.map((b) => `#${r}${g}${b}`)));

test('sobre cualquier fondo todo se lee con las ocho paletas', () => {
  const fallos: string[] = [];
  for (const fondo of FONDOS) {
    for (const { id } of PALETAS) {
      const v = coloresDeFondo(fondo, id).variables;
      const pares = [
        ...['--texto', '--suave', '--acento', '--bien', '--peligro', '--alerta'].flatMap((t) =>
          ['--fondo', '--superficie', '--superficie-2'].map((f) => [t, f]),
        ),
        ['--sobre-acento', '--acento'],
        ['--sobre-relleno', '--relleno'],
        ['--marca-texto', '--marca-fondo'],
        ['--texto', '--icono-fondo'],
      ];
      for (const [t, f] of pares) {
        if (contraste(v[t], v[f]) < 4.5) fallos.push(`${fondo} ${id} ${t}/${f}`);
      }
    }
  }
  expect(fallos).toEqual([]);
});

test('el tema sigue al color del texto', () => {
  expect(coloresDeFondo('#000000', 'chiva').tema).toBe('oscuro');
  expect(coloresDeFondo('#ffffff', 'chiva').tema).toBe('claro');
});

test('las tarjetas se distinguen incluso sobre negro y blanco puros', () => {
  for (const fondo of ['#000000', '#ffffff']) {
    expect(coloresDeFondo(fondo, 'chiva').variables['--superficie']).not.toBe(fondo);
  }
});

test('usa el acento de la paleta cuando se lee', () => {
  expect(coloresDeFondo('#ffffff', 'mora').variables['--acento']).toBe('#6b2f9c');
  expect(coloresDeFondo('#6b2f9c', 'mora').variables['--acento']).toBe('#ffffff');
});
