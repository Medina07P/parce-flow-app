import { ChevronLeft, ChevronRight, ExternalLink, Play } from 'lucide-react';
import { useEffect, useRef, useState, type TouchEvent } from 'react';
import { Link, useSearchParams } from 'react-router';
import type { PublicacionPortafolio } from '../../api/tipos';
import { sitio } from '../portafolio/redes';

/** Lo mínimo para que el reproductor funcione y deje abrir el video en su sitio. */
const SANDBOX =
  'allow-scripts allow-same-origin allow-presentation allow-popups allow-popups-to-escape-sandbox';
/** Para el reproductor de cualquier otro sitio: ni ventanas, ni formularios, ni moverse de aquí. */
const SANDBOX_AJENO = 'allow-scripts allow-same-origin allow-presentation';
/** Píxeles de lado a partir de los cuales un toque es un deslizamiento. */
const DESLIZ = 50;

function Pieza({ p, alt }: { p: PublicacionPortafolio; alt: string }) {
  const [viendo, setViendo] = useState(false);
  if (viendo && p.reproductor) {
    if (p.archivo) {
      return (
        <video
          src={p.reproductor}
          title={alt}
          controls
          autoPlay
          playsInline
          className="size-full rounded-3xl"
        />
      );
    }
    return (
      <iframe
        src={p.reproductor}
        title={alt}
        sandbox={p.red === 'web' ? SANDBOX_AJENO : SANDBOX}
        allow="autoplay; encrypted-media; fullscreen; picture-in-picture"
        className="size-full rounded-3xl border-0"
      />
    );
  }
  return (
    <>
      <img src={p.portada} alt={alt} className="bg-borde max-h-full max-w-full rounded-3xl" />
      {p.reproductor && (
        <button type="button" className="boton-principal absolute" onClick={() => setViendo(true)}>
          <Play aria-hidden size={18} fill="currentColor" />
          Reproducir
        </button>
      )}
    </>
  );
}

/** Un trabajo a pantalla completa; se pasa al siguiente sin salir (spec 33). */
export function Visor({
  publicaciones,
  actual,
  barbero,
  reservar,
}: {
  publicaciones: PublicacionPortafolio[];
  actual: PublicacionPortafolio;
  barbero: string;
  reservar: string | null;
}) {
  const [, setBusqueda] = useSearchParams();
  const i = publicaciones.findIndex((p) => p.id === actual.id);
  const toque = useRef<{ x: number; y: number } | null>(null);
  const red = sitio(actual);

  // Reemplaza la entrada: «atrás» vuelve al muro y no pieza por pieza.
  function ir(n: number) {
    const otra = publicaciones[n];
    if (otra) setBusqueda({ trabajo: otra.id }, { replace: true });
  }

  useEffect(() => {
    function tecla(e: KeyboardEvent) {
      if (e.key === 'ArrowLeft') ir(i - 1);
      else if (e.key === 'ArrowRight') ir(i + 1);
      else if (e.key === 'Escape') setBusqueda({}, { replace: true });
    }
    window.addEventListener('keydown', tecla);
    return () => window.removeEventListener('keydown', tecla);
  });

  function empieza(e: TouchEvent) {
    // Con dos dedos se está ampliando.
    const t = e.touches.length === 1 ? e.touches[0] : null;
    toque.current = t && { x: t.clientX, y: t.clientY };
  }

  function termina(e: TouchEvent) {
    const desde = toque.current;
    toque.current = null;
    if (!desde) return;
    const dx = e.changedTouches[0].clientX - desde.x;
    const dy = e.changedTouches[0].clientY - desde.y;
    if (Math.abs(dx) > DESLIZ && Math.abs(dx) > Math.abs(dy)) ir(dx < 0 ? i + 1 : i - 1);
  }

  return (
    <div className="bg-fondo fixed inset-0 z-30 overflow-y-auto">
      <div className="mx-auto max-w-md space-y-3 px-4 pt-2 pb-4">
        <Link
          to={{ search: '' }}
          replace
          className="text-acento inline-flex min-h-11 items-center gap-1 font-bold"
        >
          <ChevronLeft aria-hidden size={18} />
          {barbero}
        </Link>
        <h1 className="sr-only">Trabajo de {barbero}</h1>
        <div
          data-testid="pieza"
          className="relative flex h-[55dvh] touch-pan-y items-center justify-center"
          onTouchStart={empieza}
          onTouchEnd={termina}
        >
          <Pieza key={actual.id} p={actual} alt={actual.texto || `Trabajo de ${barbero}`} />
        </div>
        <div className="flex items-center justify-between gap-3">
          <button
            type="button"
            aria-label="Anterior"
            className="boton size-11 px-0"
            disabled={i === 0}
            onClick={() => ir(i - 1)}
          >
            <ChevronLeft aria-hidden size={20} />
          </button>
          <p aria-live="polite" className="text-suave font-bold tabular-nums">
            {i + 1} de {publicaciones.length}
          </p>
          <button
            type="button"
            aria-label="Siguiente"
            className="boton size-11 px-0"
            disabled={i === publicaciones.length - 1}
            onClick={() => ir(i + 1)}
          >
            <ChevronRight aria-hidden size={20} />
          </button>
        </div>
        {actual.texto && <p className="break-words">{actual.texto}</p>}
        {red && actual.enlace && (
          <a className="boton w-full break-all" href={actual.enlace} target="_blank" rel="noopener noreferrer">
            <ExternalLink aria-hidden size={18} />
            Abrir en {red}
          </a>
        )}
        {reservar && (
          <Link className="boton-principal w-full py-2 text-center whitespace-normal" to={reservar}>
            Reservar con {barbero}
          </Link>
        )}
      </div>
    </div>
  );
}
