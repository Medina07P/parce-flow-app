import { useCallback, useEffect, useState } from 'react';
import { ErrorApi, pedir } from '../../api/cliente';
import { useSesion } from '../../sesion/contexto';

export type Mio<T> =
  { estado: 'cargando' } | { estado: 'error'; codigo: string } | { estado: 'listo'; datos: T };

export const codigoDe = (error: unknown) =>
  error instanceof ErrorApi ? error.codigo : 'sin_conexion';

/** Como `useRecurso`, sin guardar copia en el aparato: el perfil no funciona sin conexión. */
export function useMio<T>(ruta: string): [Mio<T>, () => void] {
  const { auth } = useSesion();
  const [recurso, setRecurso] = useState<Mio<T>>({ estado: 'cargando' });
  const [intento, setIntento] = useState(0);

  useEffect(() => {
    let vigente = true;
    auth
      .token()
      .then((token) => pedir<T>(ruta, token))
      .then(
        (datos) => vigente && setRecurso({ estado: 'listo', datos }),
        (error: unknown) =>
          vigente && setRecurso({ estado: 'error', codigo: codigoDe(error) }),
      );
    return () => {
      vigente = false;
    };
  }, [auth, ruta, intento]);

  const recargar = useCallback(() => setIntento((n) => n + 1), []);
  return [recurso, recargar];
}
