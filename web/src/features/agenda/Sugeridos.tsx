import type { ClienteSugerido } from '../../api/tipos';
import { celularLegible } from './textos';

export function Sugeridos({
  lista,
  elegir,
}: {
  lista: ClienteSugerido[];
  elegir: (c: ClienteSugerido) => void;
}) {
  if (!lista.length) return null;
  return (
    <ul aria-label="Clientes registrados" className="tarjeta -mt-3 divide-y divide-superficie-2">
      {lista.map((c) => (
        <li key={c.id}>
          <button
            type="button"
            onClick={() => elegir(c)}
            className="flex min-h-11 w-full cursor-pointer flex-wrap items-center justify-between gap-x-3 px-4 py-2 text-left"
          >
            <b className="break-words">
              {c.nombre} {c.apellido}
            </b>
            <span className="text-sm whitespace-nowrap text-suave tabular-nums">
              {celularLegible(c.celular)}
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
}
