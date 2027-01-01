import { IconoInstalar } from '../../instalar/BotonInstalar';
import { ControlTema } from '../../tema/ControlTema';
import { Marca } from '../pagina/Marca';

/** El logo y el nombre de la barbería, no la marca de parce-flow. */
export function Encabezado({
  nombre,
  logo,
  fondo,
}: {
  nombre: string;
  logo?: string | null;
  /** Con color propio no hay claro ni oscuro que elegir. */
  fondo?: string | null;
}) {
  return (
    <header className="mx-auto flex max-w-md flex-wrap items-center justify-end gap-2 p-4">
      {/* Si la palabra más larga del nombre no cabe junto al tema, el tema baja a otra línea. */}
      <span className="flex max-w-full flex-1 items-center gap-3">
        {nombre && <Marca nombre={nombre} logo={logo} />}
        <span className="min-w-0 font-titulo text-lg leading-tight font-extrabold break-words">
          {nombre}
        </span>
      </span>
      <IconoInstalar />
      {!fondo && <ControlTema />}
    </header>
  );
}
