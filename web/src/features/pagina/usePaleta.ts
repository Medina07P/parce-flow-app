import { useEffect } from 'react';
import { aplicarTema, leerTema } from '../../tema/tema';
import { coloresDeFondo } from './fondo';

/** Pinta los colores de la barbería mientras se ve su página; al salir, vuelven los de la persona. */
export function usePaleta(paleta?: string, fondo?: string | null) {
  useEffect(() => {
    if (!paleta) return;
    const raiz = document.documentElement;
    raiz.dataset.paleta = paleta;
    const propio = fondo && /^#[0-9a-f]{6}$/.test(fondo) ? coloresDeFondo(fondo, paleta) : null;
    if (propio) {
      raiz.dataset.tema = propio.tema;
      for (const [nombre, valor] of Object.entries(propio.variables)) {
        raiz.style.setProperty(nombre, valor);
      }
    }
    return () => {
      delete raiz.dataset.paleta;
      if (!propio) return;
      for (const nombre of Object.keys(propio.variables)) raiz.style.removeProperty(nombre);
      aplicarTema(leerTema());
    };
  }, [paleta, fondo]);
}
