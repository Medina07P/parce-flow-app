import type { Tema } from './temas';

const llano = (texto: string) =>
  texto.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase().trim();

/** Las respuestas que tienen todas las palabras, en la pregunta o en los pasos. */
export function buscar(temas: Tema[], texto: string): Tema[] {
  const palabras = llano(texto).split(/\s+/).filter(Boolean);
  if (palabras.length === 0) return temas;
  return temas
    .map((tema) => ({
      ...tema,
      respuestas: tema.respuestas.filter((r) => {
        const todo = llano([tema.titulo, r.pregunta, ...r.pasos].join(' '));
        return palabras.every((p) => todo.includes(p));
      }),
    }))
    .filter((tema) => tema.respuestas.length > 0);
}
