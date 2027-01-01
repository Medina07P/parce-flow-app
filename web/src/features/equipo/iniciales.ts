const PARTICULAS = ['de', 'del', 'la', 'las', 'los', 'y'];

/** Las de las dos primeras palabras que dicen algo o, con una sola, sus dos primeras letras. */
export function iniciales(nombre: string) {
  // La primera palabra siempre cuenta: «La Esquina» es LE.
  const palabras = nombre
    .trim()
    .split(/\s+/)
    .filter((p, i) => i === 0 || !PARTICULAS.includes(p.toLowerCase()));
  const texto = palabras.length > 1 ? palabras[0][0] + palabras[1][0] : palabras[0].slice(0, 2);
  return texto.toUpperCase();
}
