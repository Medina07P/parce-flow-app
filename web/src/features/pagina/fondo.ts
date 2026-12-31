/** Los colores de una página del cliente a partir de su fondo (spec 15, §3). Sin efectos. */
import { PALETAS } from './paletas';

const NEGRO = '#000000';
const BLANCO = '#ffffff';
const MINIMO = 4.5;

const canales = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));

function luminancia(hex: string) {
  const [r, g, b] = canales(hex).map((v) => {
    const c = v / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contraste(a: string, b: string) {
  const [alta, baja] = [luminancia(a), luminancia(b)].sort((x, y) => y - x);
  return (alta + 0.05) / (baja + 0.05);
}

/** `parte` va de 0 (todo `a`) a 1 (todo `b`). */
function mezclar(a: string, b: string, parte: number) {
  const otros = canales(b);
  return `#${canales(a)
    .map((v, i) => Math.round(v + (otros[i] - v) * parte).toString(16).padStart(2, '0'))
    .join('')}`;
}

export function coloresDeFondo(
  fondo: string,
  paleta: string,
): { tema: 'claro' | 'oscuro'; variables: Record<string, string> } {
  const texto = contraste(fondo, BLANCO) >= contraste(fondo, NEGRO) ? BLANCO : NEGRO;
  const oscuro = texto === BLANCO;
  const contrario = oscuro ? NEGRO : BLANCO;
  // Las tarjetas van hacia el texto mientras se siga leyendo; si no, hacia el lado contrario.
  const superficie = (parte: number) => {
    const hacia = mezclar(fondo, texto, parte);
    return contraste(texto, hacia) >= MINIMO ? hacia : mezclar(fondo, contrario, parte);
  };
  const superficies = [superficie(0.08), superficie(0.14)];
  const siSeLee = (color: string) =>
    [fondo, ...superficies].every((f) => contraste(color, f) >= MINIMO) ? color : texto;

  const p = PALETAS.find((x) => x.id === paleta) ?? PALETAS[0];
  const deLaPaleta = oscuro ? p.acentoOscuro : p.acento;
  const acento = siSeLee(deLaPaleta);
  const sobre = acento === deLaPaleta ? (oscuro ? p.sobreOscuro : p.sobre) : contrario;
  const marca = p.id === 'chiva' ? ['#ffc21a', '#16130a'] : [acento, sobre];

  return {
    tema: oscuro ? 'oscuro' : 'claro',
    variables: {
      '--fondo': fondo,
      '--texto': texto,
      '--superficie': superficies[0],
      '--superficie-2': superficies[1],
      '--icono-fondo': superficies[1],
      '--borde': mezclar(fondo, texto, 0.22),
      '--suave': siSeLee(mezclar(texto, fondo, 0.25)),
      '--acento': acento,
      '--sobre-acento': sobre,
      '--relleno': acento,
      '--sobre-relleno': sobre,
      '--marca-fondo': marca[0],
      '--marca-texto': marca[1],
      '--bien': siSeLee(oscuro ? '#6fdca6' : '#146c43'),
      '--alerta': siSeLee(oscuro ? '#ffc763' : '#141414'),
      '--peligro': siSeLee(oscuro ? '#ff9a9f' : '#b3232f'),
    },
  };
}
