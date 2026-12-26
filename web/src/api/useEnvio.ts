import { useState } from 'react';
import { useSesion } from '../sesion/contexto';
import { ErrorApi, pedir, type Opciones } from './cliente';

/** Un cambio a la vez. Si falla, `error` dice por qué y lo escrito se conserva. */
export function useEnvio() {
  const { auth } = useSesion();
  const [enviando, setEnviando] = useState(false);
  const [error, setError] = useState<ErrorApi | null>(null);

  async function enviar<T>(ruta: string, opciones: Opciones): Promise<T | null> {
    setEnviando(true);
    setError(null);
    try {
      return await pedir<T>(ruta, await auth.token(), opciones);
    } catch (fallo) {
      setError(fallo instanceof ErrorApi ? fallo : new ErrorApi('sin_conexion'));
      return null;
    } finally {
      setEnviando(false);
    }
  }

  return { enviar, enviando, error };
}
