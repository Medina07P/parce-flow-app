import { Play, X } from 'lucide-react';
import type { PublicacionPortafolio } from '../../api/tipos';
import { sitio } from './redes';

interface Props {
  publicaciones: PublicacionPortafolio[];
  /** Sin él, las piezas solo se miran. */
  alTocar?: (publicacion: PublicacionPortafolio) => void;
  alQuitar?: (publicacion: PublicacionPortafolio) => void;
}

const PIEZA = 'bg-borde relative block aspect-square w-full overflow-hidden rounded-xl';

/** Los trabajos en cuadrícula de tres; los que vienen de un enlace llevan el nombre de su sitio. */
export function Muro({ publicaciones, alTocar, alQuitar }: Props) {
  return (
    <ul className="grid grid-cols-3 gap-1">
      {publicaciones.map((p, n) => {
        const red = sitio(p);
        // En Drive y en otros sitios no se sabe si es foto o video.
        const suelto = p.red === 'drive' || p.red === 'web';
        const clase = !red ? 'Foto' : suelto ? red : `Video en ${red}`;
        const nombre = clase + (p.texto ? `: ${p.texto}` : '');
        const contenido = (
          <>
            <img src={p.portada} alt={nombre} loading="lazy" className="size-full object-cover" />
            {red && (
              <span
                aria-hidden="true"
                className="absolute bottom-1 left-1 flex max-w-[calc(100%-0.5rem)] items-center gap-1 rounded-full bg-[#0f1426]/80 py-0.5 pr-2 pl-1.5 text-[0.7rem] font-bold text-white"
              >
                {!suelto && <Play size={10} fill="currentColor" />}
                <span className="truncate">{red}</span>
              </span>
            )}
          </>
        );
        return (
          <li key={p.id} className="relative">
            {alTocar ? (
              <button
                type="button"
                className={`${PIEZA} cursor-pointer`}
                onClick={() => alTocar(p)}
              >
                {contenido}
              </button>
            ) : (
              <div className={PIEZA}>{contenido}</div>
            )}
            {alQuitar && (
              <button
                type="button"
                aria-label={`Quitar publicación ${n + 1}`}
                className="absolute top-0 right-0 grid size-11 cursor-pointer place-items-center text-white"
                onClick={() => alQuitar(p)}
              >
                <span className="grid size-7.5 place-items-center rounded-full bg-[#0f1426]/85">
                  <X aria-hidden size={16} />
                </span>
              </button>
            )}
          </li>
        );
      })}
    </ul>
  );
}
