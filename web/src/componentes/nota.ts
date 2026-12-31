/** «4,8»: el promedio como se escribe aquí. */
export const nota = (promedio: number) => promedio.toFixed(1).replace('.', ',');

export const cuantas = (total: number) =>
  total === 1 ? '1 calificación' : `${total} calificaciones`;
