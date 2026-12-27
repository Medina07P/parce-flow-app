import { useCallback, useEffect, useState } from 'react';
import { ErrorApi, pedir } from '../../api/cliente';

export type Publico<T> =
  { estado: 'cargando' } | { estado: 'error'; codigo: string } | { estado: 'listo'; datos: T };

/** Como `useRecurso`, sin sesión. Con `ruta` nula no pide nada. */
export function usePublico<T>(ruta: string | null, codigo?: string): [Publico<T>, () => void] {
  const [intento, setIntento] = useState(0);
  const pedido = `${intento} ${ruta} ${codigo}`;
  const [llegado, setLlegado] = useState<{ pedido: string; recurso: Publico<T> } | null>(null);

  useEffect(() => {
    if (!ruta) return;
    let vigente = true;
    pedir<T>(ruta, null, codigo ? { cabeceras: { 'X-Codigo-Cita': codigo } } : {}).then(
      (datos) => vigente && setLlegado({ pedido, recurso: { estado: 'listo', datos } }),
      (error: unknown) =>
        vigente &&
        setLlegado({
          pedido,
          recurso: {
            estado: 'error',
            codigo: error instanceof ErrorApi ? error.codigo : 'sin_conexion',
          },
        }),
    );
    return () => {
      vigente = false;
    };
  }, [ruta, codigo, pedido]);

  const recargar = useCallback(() => setIntento((n) => n + 1), []);
  // Lo de una pregunta anterior no se muestra como respuesta de la nueva.
  return [llegado?.pedido === pedido ? llegado.recurso : { estado: 'cargando' }, recargar];
}
