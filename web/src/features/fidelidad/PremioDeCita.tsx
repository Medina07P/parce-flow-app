import { Gift } from 'lucide-react';
import type { FidelidadCita } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Mensaje } from '../../componentes/Mensaje';
import { pesos } from '../reserva/textos';
import { descuento } from './textos';

/** El avance del cliente y su premio, dentro de la hoja de la cita. */
export function PremioDeCita({
  barberia,
  cita,
  moneda,
  cambiada,
  avisar,
}: {
  barberia: string;
  cita: string;
  moneda: string;
  /** El valor de la cita cambió. */
  cambiada: () => void;
  /** El enlace de WhatsApp; sin celular no hay. */
  avisar?: (descuento: number) => string | null;
}) {
  const base = `/barberias/${barberia}/citas/${cita}`;
  const [estado, , recargar] = useRecurso<FidelidadCita>(`${base}/fidelidad`);
  const { enviar, enviando, error } = useEnvio();
  if (estado.estado !== 'listo') return null;
  const f = estado.datos;
  if (!f.activo && f.premio == null && !f.aplicado) return null;

  async function cambiar(metodo: 'POST' | 'DELETE') {
    const hecho = await enviar(`${base}/premio`, { metodo }, recargar);
    if (hecho === null) return;
    recargar();
    cambiada();
  }

  const ganado = f.aplicado ? null : f.ganado;
  const whatsapp = ganado != null ? avisar?.(ganado) : null;

  return (
    <div className="space-y-2 rounded-2xl border-2 border-borde p-3">
      <p className="flex items-center gap-2 font-bold">
        <Gift aria-hidden size={18} />
        {f.aplicado
          ? `Premio aplicado: −${pesos(f.aplicado.valor, moneda)}`
          : ganado != null
            ? `Completó la tarjeta: ganó ${descuento(ganado)}`
            : f.premio != null
              ? `Tiene premio: ${descuento(f.premio)}`
              : `Lleva ${f.sellos} de ${f.cortes}`}
      </p>
      {whatsapp && (
        <a className="boton w-full" href={whatsapp} target="_blank" rel="noreferrer">
          Avisar por WhatsApp
        </a>
      )}
      {!f.aplicado && f.premio != null && !f.participa && (
        <p className="text-sm text-suave">Esta cita no tiene un servicio que participe.</p>
      )}
      <Mensaje error={error} />
      {f.aplicado ? (
        <button
          type="button"
          className="boton w-full"
          disabled={enviando}
          onClick={() => void cambiar('DELETE')}
        >
          Quitar premio
        </button>
      ) : (
        f.premio != null &&
        f.participa && (
          <button
            type="button"
            className="boton w-full"
            disabled={enviando}
            onClick={() => void cambiar('POST')}
          >
            Aplicar premio
          </button>
        )
      )}
    </div>
  );
}
