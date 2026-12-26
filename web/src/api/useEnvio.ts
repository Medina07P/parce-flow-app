import { useState } from 'react';
import { useSesion } from '../sesion/contexto';
import { ErrorApi, pedir, type Opciones } from './cliente';

/** Un cambio a la vez. Si falla, `error` dice por qué y lo escrito se conserva. */
export function useEnvio() {
  const { auth } = useSesion();
  const [enviando, setEnviando] = useState(false);
  const [error, setError] = useState<ErrorApi | null>(null);

  async function enviar<T>(
    ruta: string,
    opciones: Opciones,
    alFallar?: (error: ErrorApi) => void,
  ): Promise<T | null> {
    setEnviando(true);
    setError(null);
    try {
      return await pedir<T>(ruta, await auth.token(), opciones);
    } catch (fallo) {
      const motivo = fallo instanceof ErrorApi ? fallo : new ErrorApi('sin_conexion');
      setError(motivo);
      alFallar?.(motivo);
      return null;
    } finally {
      setEnviando(false);
    }
  }

  const olvidar = () => setError(null);

  return { enviar, enviando, error, olvidar };
}
