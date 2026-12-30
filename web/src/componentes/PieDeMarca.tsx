import { Logo } from './Logo';

/** La firma de parce-flow en las páginas del cliente. */
export function PieDeMarca() {
  return (
    <footer className="flex flex-wrap items-center justify-center gap-x-2 gap-y-1 p-5 text-sm text-suave">
      Reservas con <Logo pequeno />
    </footer>
  );
}
