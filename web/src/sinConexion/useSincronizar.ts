import { useEffect } from 'react';
import { pedir } from '../api/cliente';
import type { CitaAgenda } from '../api/tipos';
import { CITAS_CAMBIARON } from '../componentes/MenuPanel';
import { otroDia } from '../features/agenda/textos';
import { useSesion } from '../sesion/contexto';
import { guardar, leer, quitar } from './almacen';
import { leerCola, sincronizar, suscribirCola } from './cola';
import { guardarCopia, hoyLocal } from './copias';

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

const CADA = 10 * 60_000;

/** Hoy y los siete días siguientes, para tenerlos si se va la señal. */
export function useGuardarSemana(barberia: string) {
  const { auth } = useSesion();
  useEffect(() => {
    const marca = `semana:${barberia}`;
    const traer = async () => {
      if (!navigator.onLine || Date.now() - (leer<number>(marca) ?? 0) < CADA) return;
      guardar(marca, Date.now());
      const base = `/barberias/${barberia}`;
      const hoy = hoyLocal();
      const rutas = [`${base}/servicios`, `${base}/barberos`].concat(
        Array.from({ length: 8 }, (_, n) => `${base}/agenda?fecha=${otroDia(hoy, n)}`),
      );
      const token = await auth.token();
      let fallo = false;
      // De una en una, para no cargar a la API; que falle una no quita las demás.
      for (const ruta of rutas) {
        try {
          guardarCopia(ruta, await pedir(ruta, token));
        } catch {
          fallo = true;
        }
      }
      if (fallo) quitar(marca);
    };
    // Lo que falte se reintenta la siguiente vez; lo guardado sirve igual.
    const probar = () => void traer().catch(() => quitar(marca));
    probar();
    window.addEventListener('online', probar);
    return () => window.removeEventListener('online', probar);
  }, [auth, barberia]);
}
