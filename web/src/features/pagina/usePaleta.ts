import { useEffect } from 'react';

/** Pinta la paleta de la barbería mientras se ve su página; al salir, vuelve la de parce-flow. */
export function usePaleta(paleta?: string) {
  useEffect(() => {
    if (!paleta) return;
    document.documentElement.dataset.paleta = paleta;
    return () => {
      delete document.documentElement.dataset.paleta;
    };
  }, [paleta]);
}
