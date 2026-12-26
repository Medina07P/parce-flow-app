import { Store } from 'lucide-react';
import type { Barbero } from '../../api/tipos';
import { Avatar } from '../equipo/Avatar';

/** A quién le toca: la cara del barbero o el local, si es para todos. */
export function QuienFalta({ barbero }: { barbero?: Barbero }) {
  if (barbero) return <Avatar barbero={barbero} />;
  return (
    <span
      aria-hidden="true"
      className="grid size-15 shrink-0 place-items-center rounded-2xl bg-texto text-fondo"
    >
      <Store size={28} />
    </span>
  );
}
