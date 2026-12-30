import { ChevronLeft, ExternalLink } from 'lucide-react';
import { Link, useSearchParams } from 'react-router';
import type { PublicacionPortafolio } from '../../api/tipos';
import { Muro } from '../portafolio/Muro';
import { RED_VIDEO } from '../portafolio/redes';

/** «Sus trabajos»: el muro que se ve antes de reservar. */
export function Trabajos({ publicaciones }: { publicaciones: PublicacionPortafolio[] }) {
  const [, setBusqueda] = useSearchParams();
  if (publicaciones.length === 0) return null;
  return (
    <section className="space-y-2.5">
      <h2 className="text-xl">Sus trabajos</h2>
      {/* En la dirección, para que «atrás» del teléfono vuelva al muro. */}
      <Muro publicaciones={publicaciones} alTocar={(p) => setBusqueda({ trabajo: p.id })} />
    </section>
  );
}

export function Visor({
  publicacion,
  barbero,
  reservar,
}: {
  publicacion: PublicacionPortafolio;
  barbero: string;
  reservar: string | null;
}) {
  const red = publicacion.red ? RED_VIDEO[publicacion.red] : null;
  return (
    <div className="space-y-4">
      <Link
        to={{ search: '' }}
        replace
        className="text-acento inline-flex min-h-11 items-center gap-1 font-bold"
      >
        <ChevronLeft aria-hidden size={18} />
        {barbero}
      </Link>
      <h1 className="sr-only">Trabajo de {barbero}</h1>
      <img
        src={publicacion.portada}
        alt={publicacion.texto || `Trabajo de ${barbero}`}
        className="bg-borde mx-auto block max-h-[70vh] max-w-full rounded-3xl"
      />
      {publicacion.texto && <p className="break-words">{publicacion.texto}</p>}
      {red && publicacion.enlace && (
        <a
          className="boton w-full"
          href={publicacion.enlace}
          target="_blank"
          rel="noopener noreferrer"
        >
          <ExternalLink aria-hidden size={18} />
          Ver el video en {red}
        </a>
      )}
      {reservar && (
        <Link className="boton-principal w-full py-2 text-center whitespace-normal" to={reservar}>
          Reservar con {barbero}
        </Link>
      )}
    </div>
  );
}
