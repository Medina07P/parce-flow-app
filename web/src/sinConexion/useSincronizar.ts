import { useEffect } from 'react';
import { pedir } from '../api/cliente';
import type { CitaAgenda } from '../api/tipos';
import { CITAS_CAMBIARON } from '../componentes/MenuPanel';
import { useSesion } from '../sesion/contexto';
import { leerCola, sincronizar, suscribirCola } from './cola';

/** La agenda vuelve a leer cuando algo pendiente ya subió. */
export const COLA_SUBIDA = 'parce:subida';

/** Envía lo pendiente al abrir, al volver la señal, al volver a la app y cada medio minuto. */
export function useSincronizar() {
  const { auth } = useSesion();
  useEffect(() => {
    // La cola avisa mientras se vacía: sin esto se anunciaría lo mismo varias veces.
    let subiendo = false;
    const subir = () => {
      if (subiendo || !leerCola().length) return;
      subiendo = true;
      void sincronizar(async (ruta, opciones) =>
        pedir<CitaAgenda>(ruta, await auth.token(), opciones),
      )
        .then((subidos) => {
          if (!subidos) return;
          window.dispatchEvent(new Event(COLA_SUBIDA));
          window.dispatchEvent(new Event(CITAS_CAMBIARON));
        })
        .finally(() => (subiendo = false));
    };
    subir();
    const dejar = suscribirCola(subir);
    window.addEventListener('online', subir);
    document.addEventListener('visibilitychange', subir);
    const reloj = setInterval(subir, 30_000);
    return () => {
      dejar();
      window.removeEventListener('online', subir);
      document.removeEventListener('visibilitychange', subir);
      clearInterval(reloj);
    };
  }, [auth]);
}
