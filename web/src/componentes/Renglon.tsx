import { ChevronRight } from 'lucide-react';
import type { ReactNode } from 'react';
import { Link } from 'react-router';

/** Un renglón de la tabla: con `a` lleva a otra pantalla. Va dentro de una lista. */
export function Renglon({ a, inicio, children }: { a?: string; inicio?: ReactNode; children: ReactNode }) {
  const contenido = (
    <>
      {inicio}
      <span className="min-w-0 flex-1">{children}</span>
      {a && <ChevronRight aria-hidden className="shrink-0" />}
    </>
  );
  const clase = 'flex min-h-18 items-center gap-3 py-2';
  return (
    <li className="border-b-2 border-borde">
      {a ? (
        <Link to={a} className={clase}>
          {contenido}
        </Link>
      ) : (
        <div className={clase}>{contenido}</div>
      )}
    </li>
  );
}

export function Titulo({ children }: { children: ReactNode }) {
  return <b className="font-titulo block text-lg leading-snug break-words">{children}</b>;
}
