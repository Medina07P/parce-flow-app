import { useEffect, useState } from 'react';
import { useRecurso } from '../../api/useRecurso';
import { CITAS_CAMBIARON } from '../../componentes/MenuPanel';

/**
 * Recarga cuando la API avisa de un cambio (ADR 009) y al volver a la app.
 * Devuelve `true` si no se puede escuchar.
 */
export function useSenal(barberia: string, recargar: () => void) {
  const [recurso] = useRecurso<{ senal: string }>(`/barberias/${barberia}/senal`);
  const senal = recurso.estado === 'listo' ? recurso.datos.senal : undefined;
  const [sinEscuchar, setSinEscuchar] = useState(false);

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
  }, [senal, recargar]);

  return sinEscuchar || recurso.estado === 'error';
}
