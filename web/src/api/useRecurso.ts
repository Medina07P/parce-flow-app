import { useCallback, useEffect, useState } from 'react';
import { useSesion } from '../sesion/contexto';
import { ErrorApi, pedir } from './cliente';

export type Recurso<T> =
  { estado: 'cargando' } | { estado: 'error'; codigo: string } | { estado: 'listo'; datos: T };

/** `reintentar` vuelve a «cargando»; `recargar` actualiza sin parpadear. */
export function useRecurso<T>(ruta: string): [Recurso<T>, () => void, () => void] {
  const { auth } = useSesion();
  const [{ recurso }, setGuardado] = useState<{ ruta: string; recurso: Recurso<T> }>({
    ruta,
    recurso: { estado: 'cargando' },
  });
  const [intento, setIntento] = useState({ n: 0, callado: false });

  useEffect(() => {
    let vigente = true;
    auth
      .token()
      .then((token) => pedir<T>(ruta, token))
      .then(
        (datos) => vigente && setGuardado({ ruta, recurso: { estado: 'listo', datos } }),
        (error: unknown) => {
          if (!vigente) return;
          const codigo = error instanceof ErrorApi ? error.codigo : 'sin_conexion';
          // Si falla una actualización callada, queda a la vista lo que ya había.
          setGuardado((antes) =>
            intento.callado && antes.ruta === ruta && antes.recurso.estado === 'listo'
              ? antes
              : { ruta, recurso: { estado: 'error', codigo } },
          );
        },
      );
    return () => {
      vigente = false;
    };
  }, [auth, ruta, intento]);

  const reintentar = useCallback(() => {
    setGuardado((antes) => ({ ruta: antes.ruta, recurso: { estado: 'cargando' } }));
    setIntento(({ n }) => ({ n: n + 1, callado: false }));
  }, []);
  const recargar = useCallback(() => setIntento(({ n }) => ({ n: n + 1, callado: true })), []);

  return [recurso, reintentar, recargar];
}
