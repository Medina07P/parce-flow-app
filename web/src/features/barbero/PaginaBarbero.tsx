import { ChevronLeft, CirclePause } from 'lucide-react';
import { Link, useParams } from 'react-router';
import type { BarberoOfrecido, PortadaPublica } from '../../api/tipos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { COLORES } from '../equipo/colores';
import { Bloqueo } from '../reserva/Bloqueo';
import { Encabezado } from '../reserva/Encabezado';
import { usePublico } from '../reserva/usePublico';
import { IconoRed } from './IconoRed';

const REDES = [
  ['instagram', 'Instagram'],
  ['tiktok', 'TikTok'],
  ['youtube', 'YouTube'],
  ['facebook', 'Facebook'],
] as const;

/** La página pública `/b/{slug}/con/{barbero}`. */
export function PaginaBarbero() {
  const { slug = '', barbero = '' } = useParams();
  const [portada, recargar] = usePublico<PortadaPublica>(
    `/publico/barberias/${encodeURIComponent(slug)}`,
  );
  const datos = portada.estado === 'listo' ? portada.datos : null;
  const elegido = datos?.recibe_reservas
    ? datos.barberos.find((b) => b.identificador === barbero)
    : undefined;

  return (
    <>
      <Encabezado nombre={datos?.nombre ?? ''} />
      <main className="mx-auto max-w-md px-4">
        {portada.estado === 'cargando' ? (
          <Cargando />
        ) : portada.estado === 'error' && portada.codigo !== 'no_encontrada' ? (
          <AvisoError codigo={portada.codigo} reintentar={recargar} />
        ) : datos && elegido ? (
          <Perfil slug={slug} barberia={datos.nombre} barbero={elegido} />
        ) : (
          <>
            <Bloqueo
              Icono={CirclePause}
              titulo="Esta página no está disponible"
              texto="Puedes reservar con la barbería desde su página."
            />
            <Link className="boton-principal mt-4 w-full" to={`/b/${slug}`}>
              Ir a reservar
            </Link>
          </>
        )}
      </main>
      <footer className="p-5 text-center text-sm text-suave">Reservas con parce-flow</footer>
    </>
  );
}

function Perfil({
  slug,
  barberia,
  barbero,
}: {
  slug: string;
  barberia: string;
  barbero: BarberoOfrecido;
}) {
  const redes = REDES.filter(([clave]) => barbero[clave]);
  return (
    <div className="space-y-4">
      <Link to={`/b/${slug}`} className="inline-flex min-h-11 items-center font-bold text-acento">
        <ChevronLeft aria-hidden size={18} />
        {barberia}
      </Link>
      <section className="grid justify-items-center gap-2.5 rounded-3xl border-2 border-texto bg-superficie px-4 py-5 text-center">
        {barbero.foto ? (
          <img
            src={`/v1/fotos/${barbero.foto}`}
            alt={`Foto de ${barbero.nombre}`}
            className="size-32 rounded-3xl object-cover"
          />
        ) : (
          <span
            aria-hidden="true"
            className="grid size-32 place-items-center rounded-3xl font-titulo text-4xl font-extrabold text-[#16213a]"
            style={{ background: COLORES[barbero.color]?.[1] }}
          >
            {barbero.nombre.slice(0, 2).toUpperCase()}
          </span>
        )}
        <h1 className="text-4xl break-words">{barbero.nombre}</h1>
        {barbero.descripcion && <p>{barbero.descripcion}</p>}
        {barbero.especialidades.length > 0 && (
          <ul aria-label="Especialidades" className="flex flex-wrap justify-center gap-1.5">
            {barbero.especialidades.map((e) => (
              <li key={e} className="rounded-full bg-texto px-3 py-1 text-sm font-bold text-fondo">
                {e}
              </li>
            ))}
          </ul>
        )}
      </section>
      {redes.length > 0 && (
        <nav aria-label={`Redes de ${barbero.nombre}`} className="grid grid-cols-4 gap-2">
          {redes.map(([clave, nombre]) => (
            <a
              key={clave}
              className="boton min-h-16 flex-col gap-1 px-0.5 text-xs"
              href={barbero[clave]!}
              target="_blank"
              rel="noopener noreferrer"
            >
              <IconoRed red={clave} />
              {nombre}
            </a>
          ))}
        </nav>
      )}
      <div className="sticky bottom-0 -mx-4 border-t-2 border-texto bg-superficie px-4 py-3">
        <Link
          className="boton-principal w-full py-2 text-center whitespace-normal"
          to={`/b/${slug}?barbero=${barbero.identificador}`}
        >
          Reservar con {barbero.nombre}
        </Link>
      </div>
    </div>
  );
}
