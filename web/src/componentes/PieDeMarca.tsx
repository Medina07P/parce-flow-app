import { Link } from 'react-router';
import { Logo } from './Logo';

/** La firma de parce-flow en las páginas del cliente. */
export function PieDeMarca() {
  return (
    <footer className="flex flex-wrap items-center justify-center gap-x-2 gap-y-1 p-5 text-sm text-suave">
      Reservas con <Logo pequeno />
      <Link to="/ayuda" className="inline-flex min-h-11 items-center px-2 font-bold text-acento">
        Ayuda
      </Link>
    </footer>
  );
}
