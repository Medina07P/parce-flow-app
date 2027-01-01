import { useState } from 'react';
import { claveNueva } from '../../api/clave';
import type { Medio, PendienteBarbero } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { BotonesMedio } from './BotonesMedio';

export function HojaPagar({
  barberia,
  pendiente,
  dinero,
  cerrar,
  hecho,
  recargar,
}: {
  barberia: string;
  pendiente: PendienteBarbero;
  dinero: (v: number) => string;
  cerrar: () => void;
  hecho: (aviso: string) => void;
  recargar: () => void;
}) {
  const { enviar, enviando, error } = useEnvio();
  const [medio, setMedio] = useState<Medio>('efectivo');
  const [clave, setClave] = useState(claveNueva);
  const titulo = `Pagar a ${pendiente.nombre}`;

  async function pagar() {
    const quedo = await enviar(
      `/barberias/${barberia}/caja/pagos`,
      {
        metodo: 'POST',
        cuerpo: {
          clave,
          barbero_id: pendiente.barbero_id,
          comision: pendiente.comision,
          vales: pendiente.vales,
          medio,
        },
        espera: 15000,
      },
      // El saldo nuevo llega a esta misma hoja.
      (fallo) => fallo.codigo === 'saldo_cambio' && recargar(),
    );
    if (quedo !== null) hecho('Pago registrado.');
  }

  return (
    <Hoja titulo={titulo} cerrar={cerrar}>
      <h2 className="text-xl">{titulo}</h2>
      <dl className="tarjeta space-y-1 p-4">
        <div className="flex justify-between gap-3">
          <dt>Comisiones</dt>
          <dd className="tabular-nums">{dinero(pendiente.comision)}</dd>
        </div>
        <div className="flex justify-between gap-3">
          <dt>Vales</dt>
          <dd className="tabular-nums">−{dinero(pendiente.vales)}</dd>
        </div>
        <div className="flex justify-between gap-3 text-xl font-extrabold">
          <dt>A pagar</dt>
          <dd className="tabular-nums">{dinero(pendiente.comision - pendiente.vales)}</dd>
        </div>
      </dl>
      <BotonesMedio
        elegido={medio}
        ocupado={enviando}
        elegir={(m) => {
          setMedio(m);
          setClave(claveNueva());
        }}
      />
      <Mensaje error={error} />
      <button
        type="button"
        className="boton-principal w-full"
        disabled={enviando}
        onClick={() => void pagar()}
      >
        Confirmar pago
      </button>
      <button type="button" className="boton w-full" data-foco onClick={cerrar}>
        Cancelar
      </button>
    </Hoja>
  );
}
