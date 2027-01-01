import { useState } from 'react';
import type { FidelidadCliente } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Mensaje } from '../../componentes/Mensaje';
import { diaLargo } from '../clientes/textos';
import { CampoCumple, type Cumple } from './CampoCumple';
import { cortesiaEnPalabras } from './textos';

/** El avance y los premios, en la ficha del cliente. */
export function TarjetaDeCliente({ barberia, cliente }: { barberia: string; cliente: string }) {
  const [estado, , recargar] = useRecurso<FidelidadCliente>(
    `/barberias/${barberia}/clientes/${cliente}/fidelidad`,
  );
  if (estado.estado !== 'listo') return null;
  const f = estado.datos;
  if (!f.activo && f.premios.length === 0 && !f.pide_cumple && !f.cumple) return null;
  return (
    <section className="space-y-2 border-t border-borde pt-4">
      <h2 className="text-xl">Fidelidad y cumpleaños</h2>
      {f.activo && (
        <p>
          Lleva <b>{f.sellos}</b> de <b>{f.cortes}</b>.
        </p>
      )}
      {f.premios.length > 0 && (
        <ul className="space-y-1">
          {f.premios.map((p, i) => (
            <li key={i} className="flex justify-between gap-3">
              <span className="first-letter:uppercase">
                {p.cumple ? 'Cumpleaños: ' : ''}
                {cortesiaEnPalabras(p)}
              </span>
              <span className="text-right text-suave">
                {p.usado ? `Usado el ${diaLargo(p.usado)}` : 'Disponible'}
              </span>
            </li>
          ))}
        </ul>
      )}
      {(f.pide_cumple || f.cumple) && (
        <Fecha
          key={`${f.cumple?.dia}-${f.cumple?.mes}`}
          ruta={`/barberias/${barberia}/clientes/${cliente}/cumple`}
          inicial={f.cumple ?? null}
          guardada={recargar}
        />
      )}
    </section>
  );
}

function Fecha({
  ruta,
  inicial,
  guardada,
}: {
  ruta: string;
  inicial: Cumple | null;
  guardada: () => void;
}) {
  const [cumple, setCumple] = useState(inicial);
  const { enviar, enviando, error } = useEnvio();
  async function guardar() {
    if (await enviar(ruta, { metodo: 'PUT', cuerpo: { cumple } })) guardada();
  }
  return (
    <fieldset className="space-y-2">
      <legend className="font-bold">Cumpleaños</legend>
      <CampoCumple valor={cumple} cambiar={setCumple} />
      <Mensaje error={error} />
      <button
        type="button"
        className="boton w-full"
        disabled={enviando}
        onClick={() => void guardar()}
      >
        Guardar cumpleaños
      </button>
    </fieldset>
  );
}
