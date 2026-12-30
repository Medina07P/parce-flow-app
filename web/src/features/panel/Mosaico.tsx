import { ChevronRight, type LucideIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { Link } from 'react-router';

export function Mosaico({ children }: { children: ReactNode }) {
  return <ul className="grid grid-cols-2 gap-2.5">{children}</ul>;
}

export function Baldosa({
  a,
  Icono,
  titulo,
  detalle,
  children,
}: {
  a: string;
  Icono: LucideIcon;
  titulo: string;
  detalle: string;
  children?: ReactNode;
}) {
  return (
    <li className="min-w-0">
      <Link to={a} className="tarjeta flex h-full min-h-30 flex-col justify-between gap-3 p-4">
        <span className="flex items-center justify-between">
          <span className="grid size-11 place-items-center rounded-2xl bg-icono-fondo">
            <Icono aria-hidden size={22} />
          </span>
          <ChevronRight aria-hidden size={16} className="text-suave" />
        </span>
        <span>
          <b className="font-titulo block text-lg leading-snug break-words">{titulo}</b>
          <span className="block text-sm text-suave">{detalle}</span>
          {children}
        </span>
      </Link>
    </li>
  );
}
