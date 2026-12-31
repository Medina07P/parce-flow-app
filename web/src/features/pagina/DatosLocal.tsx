import { MapPin } from 'lucide-react';
import type { PortadaPublica } from '../../api/tipos';
import { IconoRed } from '../barbero/IconoRed';
import { PortadaConLogo } from './PortadaConLogo';

const REDES = [
  ['instagram', 'Instagram'],
  ['tiktok', 'TikTok'],
  ['youtube', 'YouTube'],
  ['facebook', 'Facebook'],
] as const;

/** Lo que el dueño publica de su barbería, encima de la reserva. Lo vacío no aparece. */
export function DatosLocal({ barberia }: { barberia: PortadaPublica }) {
  const { nombre, logo, portada, descripcion, direccion, mapa } = barberia;
  const redes = REDES.filter(([clave]) => barberia[clave]);
  if (!portada && !descripcion && !direccion && !mapa && redes.length === 0) return null;
  return (
    <div className="space-y-3">
      {portada && <PortadaConLogo nombre={nombre} logo={logo} portada={portada} />}
      {descripcion && <p className="break-words">{descripcion}</p>}
      {(direccion || mapa) && (
        <div className="flex flex-wrap items-center justify-end gap-2.5">
          {direccion && (
            <p className="flex min-w-40 flex-1 items-start gap-2 wrap-anywhere">
              <MapPin aria-hidden size={18} className="mt-0.5 shrink-0 text-acento" />
              {direccion}
            </p>
          )}
          {mapa && <ComoLlegar mapa={mapa} />}
        </div>
      )}
      {redes.length > 0 && (
        <nav aria-label={`Redes de ${nombre}`} className="flex gap-2">
          {redes.map(([clave, red]) => (
            <a
              key={clave}
              className="boton w-12 px-0 text-acento"
              aria-label={red}
              href={barberia[clave]!}
              target="_blank"
              rel="noopener noreferrer"
            >
              <IconoRed red={clave} />
            </a>
          ))}
        </nav>
      )}
    </div>
  );
}

export function ComoLlegar({ mapa, ancho }: { mapa: string; ancho?: boolean }) {
  return (
    <a
      className={`boton ${ancho ? 'w-full' : 'shrink-0'}`}
      href={mapa}
      target="_blank"
      rel="noopener noreferrer"
    >
      {ancho && <MapPin aria-hidden size={18} />}
      Cómo llegar
    </a>
  );
}
