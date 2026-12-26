import { useEffect, useRef, useState } from 'react';

interface Widget {
  render: (nodo: HTMLElement, opciones: Record<string, unknown>) => string;
  remove: (id: string) => void;
}
declare global {
  interface Window {
    turnstile?: Widget;
  }
}

const SCRIPT = 'https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit';
/** Clave de prueba de Cloudflare: siempre aprueba. */
const DE_PRUEBA = '1x00000000000000000000AA';

let carga: Promise<void> | null = null;

function cargar() {
  carga ??= new Promise((listo, fallo) => {
    const script = document.createElement('script');
    script.src = SCRIPT;
    script.onload = () => listo();
    script.onerror = () => {
      script.remove();
      carga = null;
      fallo(new Error('sin Turnstile'));
    };
    document.head.append(script);
  });
  return carga;
}

/** El comprobante sirve una sola vez: para pedir otro se vuelve a montar (`key`). */
export function Turnstile({ alTener }: { alTener: (comprobante: string) => void }) {
  const caja = useRef<HTMLDivElement>(null);
  const clave: string =
    import.meta.env.VITE_TURNSTILE_SITE_KEY || (import.meta.env.DEV ? DE_PRUEBA : '');
  const [fallo, setFallo] = useState(false);

  useEffect(() => {
    if (!clave) return;
    let id: string | undefined;
    let vigente = true;
    cargar().then(
      () => {
        if (!vigente || !caja.current || !window.turnstile) return;
        id = window.turnstile.render(caja.current, {
          sitekey: clave,
          callback: alTener,
          'expired-callback': () => alTener(''),
          theme: document.documentElement.dataset.tema === 'oscuro' ? 'dark' : 'light',
          language: 'es',
        });
      },
      () => vigente && setFallo(true),
    );
    return () => {
      vigente = false;
      if (id) window.turnstile?.remove(id);
    };
  }, [clave, alTener]);

  if (!clave || fallo) {
    return (
      <p role="alert" className="font-medium text-peligro">
        No se pudo cargar la verificación. Recarga la página.
      </p>
    );
  }
  return <div ref={caja} className="min-h-16" />;
}
