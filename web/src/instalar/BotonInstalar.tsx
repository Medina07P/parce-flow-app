import { Download, X } from 'lucide-react';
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

/** Lo común a las tres formas de ofrecerla: qué se puede hacer y la hoja con los pasos. */
function useInstalar() {
  const actual = useSyncExternalStore(suscribir, modo);
  const [pasos, setPasos] = useState<keyof typeof PASOS | null>(null);
  const esApple = /iPhone|iPad|iPod|Macintosh/.test(navigator.userAgent);

  async function instalar() {
    if (actual !== 'cuadro') return setPasos(actual!);
    try {
      await pedirInstalacion();
    } catch {
      setPasos('android');
    }
  }

  const hoja = pasos && (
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
  );

  return { actual, instalar: () => void instalar(), hoja };
}

/** «Instalar la app»: el cuadro del navegador si lo permite; si no, los pasos. */
export function BotonInstalar() {
  const { actual, instalar, hoja } = useInstalar();
  if (!actual) return null;
  return (
    <>
      <button type="button" className="boton w-full" onClick={instalar}>
        <Download aria-hidden size={18} />
        Instalar la app
      </button>
      {hoja}
    </>
  );
}

/** El acceso fijo del encabezado. */
export function IconoInstalar() {
  const { actual, instalar, hoja } = useInstalar();
  if (!actual) return null;
  return (
    <>
      <button
        type="button"
        aria-label="Instalar la app"
        className="grid size-12 shrink-0 cursor-pointer place-items-center rounded-full bg-superficie text-texto"
        onClick={instalar}
      >
        <Download aria-hidden size={20} />
      </button>
      {hoja}
    </>
  );
}

/** Se oculta solo en esta visita: al volver a entrar, sale otra vez. */
const OCULTO = 'instalar:oculto';

/** La tarjeta que sale al entrar. Empuja la página en vez de flotar: así no tapa ningún botón. */
export function AvisoInstalar() {
  const { actual, instalar, hoja } = useInstalar();
  const [oculto, setOculto] = useState(() => sessionStorage.getItem(OCULTO) !== null);
  if (!actual) return null;

  function ocultar() {
    sessionStorage.setItem(OCULTO, 'si');
    setOculto(true);
  }

  return (
    <>
      {!oculto && (
        <div className="px-3 pt-[calc(0.75rem+env(safe-area-inset-top))]">
          <section
            aria-label="Instalar la app"
            className="tarjeta mx-auto flex max-w-md flex-wrap items-center justify-end gap-2 border-2 border-borde p-3"
          >
            {/* Con letra grande en un celular angosto, «Instalar» baja a otra línea. */}
            <p className="min-w-0 flex-[1_1_9rem] leading-tight font-bold">
              Ten parce-flow a un toque
            </p>
            <button type="button" className="boton-principal" onClick={instalar}>
              Instalar
            </button>
            <button
              type="button"
              aria-label="Ocultar"
              className="grid size-11 shrink-0 cursor-pointer place-items-center rounded-full text-suave"
              onClick={ocultar}
            >
              <X aria-hidden size={20} />
            </button>
          </section>
        </div>
      )}
      {hoja}
    </>
  );
}
