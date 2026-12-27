import { ControlTema } from '../../tema/ControlTema';

/** Las iniciales y el nombre de la barbería, no la marca. */
export function Encabezado({ nombre }: { nombre: string }) {
  return (
    <header className="mx-auto flex max-w-md flex-wrap items-center justify-end gap-2 p-4">
      {/* Si la palabra más larga del nombre no cabe junto al tema, el tema baja a otra línea. */}
      <span className="flex max-w-full flex-1 items-center gap-3">
        {nombre && (
          <span
            aria-hidden="true"
            className="grid size-11 shrink-0 place-items-center rounded-xl bg-chiva-amarillo font-titulo font-extrabold text-[#16213a]"
          >
            {nombre
              .split(/\s+/)
              .slice(0, 2)
              .map((p) => p[0])
              .join('')
              .toUpperCase()}
          </span>
        )}
        <span className="min-w-0 font-titulo text-lg leading-tight font-extrabold break-words">
          {nombre}
        </span>
      </span>
      <ControlTema />
    </header>
  );
}
