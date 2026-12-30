import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { expect, test } from 'vitest';
import { PALETAS } from './paletas';

const css = readFileSync(resolve(process.cwd(), 'src/index.css'), 'utf8');

type Variables = Record<string, string>;

/** Las variables de los bloques cuyo selector es exactamente `selector`, en orden. */
function bloque(selector: string): Variables {
  const limpio = selector.replace(/[[\]().]/g, '\\$&');
  const hallados = css.matchAll(new RegExp(`(?<=^|\\n)${limpio}\\s*\\{([^}]*)\\}`, 'g'));
  const pares = [...hallados].flatMap((h) => [...h[1].matchAll(/(--[\w-]+)\s*:\s*([^;]+);/g)]);
  return Object.fromEntries(pares.map((m) => [m[1], m[2].trim()]));
}

/** Lo que aplica el navegador a `<html data-paleta data-tema>`, en orden de precedencia. */
function variables(paleta: string, oscuro: boolean): Variables {
  return {
    ...bloque(':root'),
    ...(oscuro ? bloque(":root[data-tema='oscuro']") : {}),
    ...(paleta === 'chiva' ? {} : bloque(":root[data-paleta]:not([data-paleta='chiva'])")),
    ...bloque(`:root[data-paleta='${paleta}']`),
    ...(oscuro ? bloque(`:root[data-paleta='${paleta}'][data-tema='oscuro']`) : {}),
  };
}

function color(v: Variables, nombre: string): string {
  const valor = v[nombre];
  const otra = /^var\((--[\w-]+)\)$/.exec(valor);
  return otra ? color(v, otra[1]) : valor;
}

function luminancia(hex: string) {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contraste(a: string, b: string) {
  const [claro, oscuro] = [luminancia(a), luminancia(b)].sort((x, y) => y - x);
  return (claro + 0.05) / (oscuro + 0.05);
}

test.each(PALETAS.flatMap(({ id }) => [[id, 'claro'] as const, [id, 'oscuro'] as const]))(
  '%s se lee en %s',
  (paleta, tema) => {
    const v = variables(paleta, tema === 'oscuro');
    for (const [texto, fondo] of [
      ['--sobre-acento', '--acento'],
      ['--acento', '--fondo'],
      ['--acento', '--superficie'],
      ['--marca-texto', '--marca-fondo'],
    ]) {
      const razon = contraste(color(v, texto), color(v, fondo));
      expect(razon, `${texto} sobre ${fondo}`).toBeGreaterThanOrEqual(4.5);
    }
  },
);

test.each(PALETAS.filter((p) => p.id !== 'chiva'))(
  'la muestra de $id es la franja que se pinta',
  ({ id, franja }) => {
    const v = variables(id, false);
    const pintada = ['--chiva-amarillo', '--chiva-azul', '--chiva-rojo', '--chiva-verde'];
    expect(pintada.map((n) => color(v, n))).toEqual([...franja]);
  },
);

test.each(PALETAS)('el punto de $id usa su acento claro', ({ id, acento }) => {
  expect(color(variables(id, false), '--acento')).toBe(acento);
});
