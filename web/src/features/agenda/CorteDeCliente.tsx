import type { Corte } from '../../api/tipos';
import { FotoPrivada } from '../../componentes/FotoPrivada';
import { useMio } from '../mi/useMio';

/** Se pide al abrir la cita y no entra en la copia del aparato. */
export function CorteDeCliente({ barberia, cita }: { barberia: string; cita: string }) {
  const ruta = `/barberias/${barberia}/citas/${cita}/corte`;
  const [corte] = useMio<Corte>(ruta);
  if (corte.estado !== 'listo') return null;
  const { nota, perfil, fotos } = corte.datos;
  if (!nota && !perfil && fotos.length === 0) return null;
  return (
    <section className="space-y-2" aria-labelledby="su-corte">
      <h3 id="su-corte" className="text-xl">
        Su corte
      </h3>
      {(perfil || nota) && (
        <div className="flex items-center gap-3">
          {perfil && (
            <FotoPrivada
              ruta={`${ruta}/fotos/${perfil}`}
              alt="Foto del cliente"
              className="size-14 shrink-0 rounded-full"
            />
          )}
          <p className="min-w-0 break-words whitespace-pre-line">{nota}</p>
        </div>
      )}
      {fotos.length > 0 && (
        <ul className="grid grid-cols-3 gap-2">
          {fotos.map((id, i) => (
            <li key={id}>
              <FotoPrivada
                ruta={`${ruta}/fotos/${id}`}
                alt={`Foto ${i + 1} del corte`}
                className="aspect-square w-full rounded-2xl"
              />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
