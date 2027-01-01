import type { DiaCaja } from '../../api/tipos';

/** Hoy se ve lo que falta por pagar; otro día, lo que le tocó ese día. */
export function Barberos({
  datos,
  dinero,
  pagar,
}: {
  datos: DiaCaja;
  dinero: (v: number) => string;
  pagar: (barbero: string) => void;
}) {
  const hoy = datos.fecha === datos.hoy;
  const ids = [
    ...new Set([...datos.barberos.map((b) => b.id), ...datos.pendientes.map((p) => p.barbero_id)]),
  ];
  if (ids.length === 0) {
    return <p className="text-center text-suave">Todavía no hay citas atendidas este día.</p>;
  }
  return (
    <div className="space-y-2">
      <h2 className="text-xl">Barberos</h2>
      {ids.map((id) => {
        const del = datos.barberos.find((b) => b.id === id);
        const debe = datos.pendientes.find((p) => p.barbero_id === id);
        const nombre = del?.nombre ?? debe?.nombre ?? '';
        const queda = (debe?.comision ?? 0) - (debe?.vales ?? 0);
        return (
          <div key={id} className="tarjeta space-y-2 p-4">
            <div className="flex justify-between gap-3">
              <span className="min-w-0 break-words">
                <b>{nombre}</b>
                {del && (
                  <span className="block text-sm text-suave">
                    {`${del.atendidas} ${del.atendidas === 1 ? 'cita' : 'citas'} · ${dinero(del.cobrado)}`}
                  </span>
                )}
                {hoy && !!debe?.vales && (
                  <span className="block text-sm text-suave">{`Vales ${dinero(debe.vales)}`}</span>
                )}
              </span>
              <span className="text-right">
                <span className="block text-sm text-suave">{hoy ? 'Por pagar' : 'Le toca'}</span>
                <b className="tabular-nums">{dinero(hoy ? queda : (del?.comision ?? 0))}</b>
              </span>
            </div>
            {hoy && debe && debe.comision > 0 && queda >= 0 && (
              <button
                type="button"
                className="boton w-full"
                aria-label={`Pagar a ${nombre}`}
                onClick={() => pagar(id)}
              >
                Pagar
              </button>
            )}
            {hoy && queda < 0 && (
              <p className="text-sm text-suave">
                Los vales superan la comisión: queda para después.
              </p>
            )}
          </div>
        );
      })}
    </div>
  );
}
