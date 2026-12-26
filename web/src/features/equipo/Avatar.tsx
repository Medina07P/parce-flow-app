import type { Barbero } from '../../api/tipos';
import { COLORES } from './colores';

function iniciales(nombre: string) {
  const palabras = nombre.trim().split(/\s+/);
  const texto = palabras.length > 1 ? palabras[0][0] + palabras[1][0] : palabras[0].slice(0, 2);
  return texto.toUpperCase();
}

/** La foto del barbero o, sin ella, sus iniciales sobre su color. */
export function Avatar({ barbero, grande = false }: { barbero: Barbero; grande?: boolean }) {
  const tamano = grande ? 'size-28 rounded-3xl text-4xl' : 'size-15 rounded-2xl text-2xl';
  const apagado = barbero.activo ? '' : 'opacity-65 grayscale';
  if (barbero.foto) {
    return <img src={barbero.foto} alt="" className={`shrink-0 object-cover ${tamano} ${apagado}`} />;
  }
  return (
    <span
      aria-hidden="true"
      className={`font-titulo grid shrink-0 place-items-center font-extrabold text-[#16213a] ${tamano} ${apagado}`}
      style={{ background: COLORES[barbero.color]?.[1] }}
    >
      {iniciales(barbero.nombre)}
    </span>
  );
}
