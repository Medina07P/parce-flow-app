import { useCallback, useEffect, useState } from 'react';
import { useSesion } from '../sesion/contexto';
import { guardarCopia, leerCopia, olvidarCopia } from '../sinConexion/copias';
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
    // Con una copia a mano no se espera a una señal que no llega.
    const espera = leerCopia(ruta) === undefined ? undefined : 8000;
    auth
      .token()
      .then((token) => pedir<T>(ruta, token, { espera }))
      .then(
        (datos) => {
          guardarCopia(ruta, datos);
          if (vigente) setGuardado({ ruta, recurso: { estado: 'listo', datos } });
        },
        (error: unknown) => {
          if (!vigente) return;
          const codigo = error instanceof ErrorApi ? error.codigo : 'sin_conexion';
          if (['no_encontrada', 'sin_permiso', 'barberia_suspendida'].includes(codigo)) {
            olvidarCopia(ruta);
          }
          const copia = codigo === 'sin_conexion' ? leerCopia<T>(ruta) : undefined;
          // Si falla una actualización callada, queda a la vista lo que ya había; sin señal,
          // la copia, que trae la hora al día.
          setGuardado((antes) =>
            intento.callado &&
            copia === undefined &&
            antes.ruta === ruta &&
            antes.recurso.estado === 'listo'
              ? antes
              : {
                  ruta,
                  recurso:
                    copia === undefined
                      ? { estado: 'error', codigo }
                      : { estado: 'listo', datos: copia },
                },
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
