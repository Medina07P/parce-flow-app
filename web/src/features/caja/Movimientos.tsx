import { Trash2, Undo2 } from 'lucide-react';
import { useState } from 'react';
import type { Movimiento } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Confirmar } from '../../componentes/Confirmar';
import { Mensaje } from '../../componentes/Mensaje';
import { hora12 } from '../horario/horas';
import { MEDIOS } from './medios';
import { detalleDe, tituloDe } from './textosCaja';

export function Movimientos({
  barberia,
  lista,
  dinero,
  hecho,
}: {
  barberia: string;
  lista: Movimiento[];
  dinero: (v: number) => string;
  hecho: (aviso: string) => void;
}) {
  const { enviar, error } = useEnvio();
  const [quitando, setQuitando] = useState<Movimiento | null>(null);
  if (lista.length === 0) return null;
  const pago = quitando?.tipo === 'pago';

  async function quitar(m: Movimiento) {
    setQuitando(null);
    const ruta = m.tipo === 'pago' ? 'pagos' : 'salidas';
    const quedo = await enviar(`/barberias/${barberia}/caja/${ruta}/${m.id}`, {
      metodo: 'DELETE',
    });
    if (quedo !== null) hecho(m.tipo === 'pago' ? 'Pago anulado.' : 'Borrado.');
  }

  return (
    <div className="space-y-2">
      <h2 className="text-xl">Movimientos</h2>
      <Mensaje error={error} />
      {lista.map((m) => (
        <div key={m.id} className="tarjeta flex items-center justify-between gap-3 p-4">
          <span className="min-w-0 break-words">
            <b>{tituloDe(m)}</b>
            <span className="block text-sm text-suave">{detalleDe(m, hora12(m.hora), MEDIOS)}</span>
          </span>
          <span className="flex shrink-0 items-center gap-2">
            <b className="tabular-nums">−{dinero(m.valor)}</b>
            {m.borrable && (
              <button
                type="button"
                className="boton w-12 rounded-full px-0"
                aria-label={
                  m.tipo === 'pago'
                    ? `Anular pago a ${m.barbero}`
                    : `Borrar ${m.tipo}${m.barbero ? ` de ${m.barbero}` : ''}`
                }
                onClick={() => setQuitando(m)}
              >
                {m.tipo === 'pago' ? (
                  <Undo2 aria-hidden size={18} />
                ) : (
                  <Trash2 aria-hidden size={18} />
                )}
              </button>
            )}
          </span>
        </div>
      ))}
      {quitando && (
        <Confirmar
          titulo={pago ? '¿Anular este pago?' : `¿Borrar este ${quitando.tipo}?`}
          detalle={
            pago
              ? 'Las comisiones y los vales vuelven a quedar pendientes.'
              : `${tituloDe(quitando)} por ${dinero(quitando.valor)}.`
          }
          si={pago ? 'Anular pago' : 'Borrar'}
          confirmar={() => void quitar(quitando)}
          volver={() => setQuitando(null)}
        />
      )}
    </div>
  );
}
