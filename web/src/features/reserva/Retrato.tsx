import type { BarberoOfrecido } from '../../api/tipos';
import { iniciales } from '../equipo/iniciales';
import { COLORES } from '../equipo/colores';

/** La foto del barbero o, sin ella, sus iniciales sobre su color. */
export function Retrato({ barbero }: { barbero: BarberoOfrecido }) {
  if (barbero.foto) {
    return (
      <img
        src={`/v1/fotos/${barbero.foto}`}
        alt=""
        className="size-12 shrink-0 rounded-2xl object-cover"
      />
    );
  }
  return (
    <span
      aria-hidden="true"
      className="grid size-12 shrink-0 place-items-center rounded-2xl font-titulo text-lg font-extrabold text-[#16213a]"
      style={{ background: COLORES[barbero.color]?.[1] }}
    >
      {iniciales(barbero.nombre)}
    </span>
  );
}
