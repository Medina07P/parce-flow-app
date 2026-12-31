/** Lo que queda en el celular para trabajar sin conexión (spec 07e). Se borra al salir. */
const PREFIJO = 'parce:sc:';
const DUENO = 'dueno';

export function leer<T>(clave: string): T | undefined {
  const texto = localStorage.getItem(PREFIJO + clave);
  if (texto === null) return undefined;
  try {
    return JSON.parse(texto) as T;
  } catch {
    return undefined;
  }
}

export function guardar(clave: string, valor: unknown) {
  try {
    localStorage.setItem(PREFIJO + clave, JSON.stringify(valor));
  } catch {
    // Sin espacio se sigue trabajando en línea.
  }
}

export const quitar = (clave: string) => localStorage.removeItem(PREFIJO + clave);

export const claves = () =>
  Object.keys(localStorage)
    .filter((clave) => clave.startsWith(PREFIJO))
    .map((clave) => clave.slice(PREFIJO.length));

export const borrarDatos = () => claves().forEach(quitar);

/** Si entra otra persona en el mismo celular, no hereda nada. */
export function asegurarDueno(correo: string) {
  const antes = leer<string>(DUENO);
  if (antes && antes !== correo) borrarDatos();
  guardar(DUENO, correo);
}
