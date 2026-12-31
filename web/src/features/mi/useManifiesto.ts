import { useEffect } from 'react';

/** Si la instalan desde esta pantalla, el icono abre lo que diga ese manifiesto. */
export function useManifiesto(href: string) {
  useEffect(() => {
    const enlace = document.querySelector('link[rel="manifest"]');
    if (!enlace) return;
    const antes = enlace.getAttribute('href') ?? '';
    enlace.setAttribute('href', href);
    return () => enlace.setAttribute('href', antes);
  }, [href]);
}
