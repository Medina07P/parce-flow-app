const INICIAL = '#1f2a44';

/** Claro y oscuro, o un color propio. `''` significa claro y oscuro. */
export function ElegirFondo({ valor, cambiar }: { valor: string; cambiar: (fondo: string) => void }) {
  return (
    <fieldset className="space-y-2">
      <legend className="font-bold">Fondo de tu página</legend>
      {[
        { nombre: 'Claro y oscuro', propio: false },
        { nombre: 'Mi color', propio: true },
      ].map(({ nombre, propio }) => (
        <label key={nombre} className="flex min-h-11 cursor-pointer items-center gap-3">
          <input
            type="radio"
            name="fondo"
            className="size-5 accent-(--relleno)"
            checked={Boolean(valor) === propio}
            onChange={() => cambiar(propio ? INICIAL : '')}
          />
          {nombre}
        </label>
      ))}
      {valor && (
        <label className="flex items-center gap-3 font-bold">
          Color de fondo
          <input
            type="color"
            className="h-12 w-20 cursor-pointer rounded-xl border-2 border-borde bg-superficie p-1"
            value={valor}
            onChange={(e) => cambiar(e.target.value)}
          />
        </label>
      )}
    </fieldset>
  );
}
