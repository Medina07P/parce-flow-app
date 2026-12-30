/** Las de las dos primeras palabras o, con una sola, sus dos primeras letras. */
export function iniciales(nombre: string) {
  const palabras = nombre.trim().split(/\s+/);
  const texto = palabras.length > 1 ? palabras[0][0] + palabras[1][0] : palabras[0].slice(0, 2);
  return texto.toUpperCase();
}
