import { useEffect, useState } from 'react';
import { useRecurso } from '../../api/useRecurso';
import { CITAS_CAMBIARON } from '../../componentes/MenuPanel';

/**
 * Recarga cuando la API avisa de un cambio (ADR 009), al volver a la app y al volver la señal.
 * Devuelve `true` si no se puede escuchar.
 */
export function useSenal(barberia: string, recargar: () => void) {
  const [recurso, , renovar] = useRecurso<{ senal: string }>(`/barberias/${barberia}/senal`);
  const senal = recurso.estado === 'listo' ? recurso.datos.senal : undefined;
  const [sinEscuchar, setSinEscuchar] = useState(false);
  const [vuelta, setVuelta] = useState(0);

  // Sin señal no se pudo escuchar: al volver, se intenta de nuevo.
  useEffect(() => {
    const volvio = () => {
      setSinEscuchar(false);
      setVuelta((v) => v + 1);
      renovar();
      recargar();
    };
    window.addEventListener('online', volvio);
    return () => window.removeEventListener('online', volvio);
  }, [renovar, recargar]);

  useEffect(() => {
    const alDia = () => {
      recargar();
      window.dispatchEvent(new Event(CITAS_CAMBIARON));
    };
    const alVolver = () => {
      if (document.visibilityState === 'visible') alDia();
    };
    document.addEventListener('visibilitychange', alVolver);

    let dejar: (() => void) | undefined;
    let vigente = true;
    const fallar = () => {
      if (vigente) setSinEscuchar(true);
    };
    if (senal) {
      // Firestore pesa: solo se descarga en las pantallas que lo escuchan.
      import('../../sesion/firestore')
        .then(({ escucharSenal }) => {
          if (vigente) dejar = escucharSenal(senal, alDia, fallar);
        })
        .catch(fallar);
    }
    return () => {
      vigente = false;
      dejar?.();
      document.removeEventListener('visibilitychange', alVolver);
    };
  }, [senal, recargar, vuelta]);

  return sinEscuchar || recurso.estado === 'error';
}
