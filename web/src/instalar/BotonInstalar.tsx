import { Download } from 'lucide-react';
import { useState, useSyncExternalStore } from 'react';
import { Hoja } from '../componentes/Hoja';
import { modo, pedirInstalacion, suscribir, type Modo } from './instalacion';

const PASOS: Record<Exclude<Modo, 'cuadro' | null>, string[]> = {
  iphone: [
    'Toca Compartir, el cuadro con una flecha hacia arriba.',
    'Elige “Agregar a inicio”.',
    'Abre parce-flow desde el icono.',
  ],
  android: [
    'Abre el menú del navegador, los tres puntos.',
    'Elige “Instalar aplicación” o “Agregar a pantalla principal”.',
    'Si ya la instalaste, búscala en tu pantalla de inicio.',
  ],
  dentro: [
    'Desde aquí no se puede instalar.',
    'Abre el menú de esta aplicación y elige abrir en el navegador.',
  ],
};

/** «Instalar la app»: el cuadro del navegador si lo permite; si no, los pasos. */
export function BotonInstalar() {
  const actual = useSyncExternalStore(suscribir, modo);
  const [pasos, setPasos] = useState<keyof typeof PASOS | null>(null);
  if (!actual) return null;
  const esApple = /iPhone|iPad|iPod|Macintosh/.test(navigator.userAgent);

  async function instalar() {
    if (actual !== 'cuadro') return setPasos(actual!);
    try {
      await pedirInstalacion();
    } catch {
      setPasos('android');
    }
  }

  return (
    <>
      <button type="button" className="boton w-full" onClick={() => void instalar()}>
        <Download aria-hidden size={18} />
        Instalar la app
      </button>
      {pasos && (
        <Hoja titulo="Instalar la app" cerrar={() => setPasos(null)}>
          <h2 className="text-xl">Instalar la app</h2>
          <ol className="list-decimal space-y-2 pl-5">
            {PASOS[pasos].map((paso) => (
              <li key={paso}>{paso}</li>
            ))}
            {pasos === 'dentro' && (
              <li>{`Abre esta página en ${esApple ? 'Safari' : 'Chrome'} e instálala desde allí.`}</li>
            )}
          </ol>
          <button type="button" data-foco className="boton w-full" onClick={() => setPasos(null)}>
            Entendido
          </button>
        </Hoja>
      )}
    </>
  );
}
