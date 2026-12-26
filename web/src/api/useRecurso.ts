import { useCallback, useEffect, useState } from 'react';
import { useSesion } from '../sesion/contexto';
import { ErrorApi, pedir } from './cliente';

export type Recurso<T> =
  | { estado: 'cargando' }
  | { estado: 'error'; codigo: string }
  | { estado: 'listo'; datos: T };

export function useRecurso<T>(ruta: string): [Recurso<T>, () => void] {
  const { auth } = useSesion();
  const [recurso, setRecurso] = useState<Recurso<T>>({ estado: 'cargando' });
  const [intento, setIntento] = useState(0);

  useEffect(() => {
    let vigente = true;
    auth
      .token()
      .then((token) => pedir<T>(ruta, token))
      .then(
        (datos) => vigente && setRecurso({ estado: 'listo', datos }),
        (error: unknown) =>
          vigente &&
          setRecurso({
            estado: 'error',
            codigo: error instanceof ErrorApi ? error.codigo : 'sin_conexion',
          }),
      );
    return () => {
      vigente = false;
    };
  }, [auth, ruta, intento]);

  const reintentar = useCallback(() => {
    setRecurso({ estado: 'cargando' });
    setIntento((n) => n + 1);
  }, []);

  return [recurso, reintentar];
}
