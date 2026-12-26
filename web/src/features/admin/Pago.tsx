import { useState, type FormEvent } from 'react';
import type { DetalleBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { hoy } from './formato';
import { Mensaje } from '../../componentes/Mensaje';

interface Props {
  barberia: DetalleBarberia;
  guardado: (detalle: DetalleBarberia) => void;
  descartar: () => void;
}

export function Pago({ barberia, guardado, descartar }: Props) {
  const { enviar, enviando, error } = useEnvio();
  // La misma clave en cada reintento: así un pago no se registra dos veces.
  const [clave] = useState(() => crypto.randomUUID());
  const [fecha, setFecha] = useState(hoy);
  const [valor, setValor] = useState(barberia.moneda === 'COP' ? '40.000' : '');
  const [medio, setMedio] = useState('nequi');
  const [hasta, setHasta] = useState(barberia.siguiente_paga_hasta);

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    const limpio = valor.replace(/[.\s]/g, '');
    const detalle = await enviar<DetalleBarberia>(`/admin/barberias/${barberia.id}/pagos`, {
      metodo: 'POST',
      cabeceras: { 'Idempotency-Key': clave },
      cuerpo: {
        fecha,
        valor: /^\d+$/.test(limpio) ? Number(limpio) : 0,
        medio,
        paga_hasta: hasta,
      },
    });
    if (detalle) guardado(detalle);
  }

  return (
    <form
      aria-label="Registrar pago"
      className="space-y-3 rounded-2xl border-2 border-borde bg-superficie p-4"
      onSubmit={(e) => void guardar(e)}
    >
      <h2 className="text-xl">Registrar pago</h2>
      <div className="grid grid-cols-2 gap-2">
        <label className="block font-bold">
          Fecha
          <input
            className="campo mt-1"
            type="date"
            required
            value={fecha}
            onChange={(e) => setFecha(e.target.value)}
          />
        </label>
        <label className="block font-bold">
          Valor ({barberia.moneda})
          <input
            className="campo mt-1"
            inputMode="numeric"
            required
            value={valor}
            onChange={(e) => setValor(e.target.value)}
          />
        </label>
      </div>
      <label className="block font-bold">
        Medio
        <select className="campo mt-1" value={medio} onChange={(e) => setMedio(e.target.value)}>
          <option value="nequi">Nequi</option>
          <option value="transferencia">Transferencia</option>
          <option value="efectivo">Efectivo</option>
          <option value="otro">Otro</option>
        </select>
      </label>
      <div>
        <label className="block font-bold">
          Queda paga hasta
          <input
            className="campo mt-1"
            type="date"
            required
            value={hasta}
            onChange={(e) => setHasta(e.target.value)}
          />
        </label>
        <p className="mt-1 text-sm text-suave">
          Un mes más, contado desde hoy o desde la fecha actual, la que sea posterior.
        </p>
      </div>
      <Mensaje error={error} />
      <button type="submit" className="boton-principal w-full" disabled={enviando}>
        Guardar pago
      </button>
      <button type="button" className="boton w-full" onClick={descartar}>
        Descartar
      </button>
    </form>
  );
}
