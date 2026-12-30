import { ChevronRight } from 'lucide-react';
import type { ReactNode } from 'react';
import { Link } from 'react-router';

/** Un renglón de la tabla: con `a` lleva a otra pantalla. Va dentro de una lista. */
interface Props {
  a?: string;
  /** Lo que viaja con la navegación a `a`. */
  state?: unknown;
  inicio?: ReactNode;
  children: ReactNode;
}

export function Renglon({ a, state, inicio, children }: Props) {
  const contenido = (
    <>
      {inicio}
      <span className="min-w-0 flex-1">{children}</span>
      {a && <ChevronRight aria-hidden className="shrink-0" />}
    </>
  );
  const clase = 'flex min-h-18 items-center gap-3 px-4 py-3';
  return (
    <li className="tarjeta">
      {a ? (
        <Link to={a} state={state} className={`${clase} rounded-[inherit]`}>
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
