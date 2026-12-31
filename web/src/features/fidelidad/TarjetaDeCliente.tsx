import type { FidelidadCliente } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { diaLargo } from '../clientes/textos';
import { descuento } from './textos';

/** El avance y los premios, en la ficha del cliente. */
export function TarjetaDeCliente({ barberia, cliente }: { barberia: string; cliente: string }) {
  const [estado] = useRecurso<FidelidadCliente>(
    `/barberias/${barberia}/clientes/${cliente}/fidelidad`,
  );
  if (estado.estado !== 'listo') return null;
  const f = estado.datos;
  if (!f.activo && f.premios.length === 0) return null;
  return (
    <section className="space-y-2 border-t border-borde pt-4">
      <h2 className="text-xl">Fidelidad</h2>
      {f.activo && (
        <p>
          Lleva <b>{f.sellos}</b> de <b>{f.cortes}</b>.
        </p>
      )}
      {f.premios.length > 0 && (
        <ul className="space-y-1">
          {f.premios.map((p, i) => (
            <li key={i} className="flex justify-between gap-3">
              <span className="first-letter:uppercase">{descuento(p.descuento)}</span>
              <span className="text-right text-suave">
                {p.usado ? `Usado el ${diaLargo(p.usado)}` : 'Disponible'}
              </span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
