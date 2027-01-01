import type { MiCajaDatos, Movimiento, PanelBarberia } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { diaCorto, pesos } from '../reserva/textos';
import { MEDIOS } from './medios';
import { detalleDe } from './textosCaja';

export function MiCaja() {
  return <ConBarberia>{(barberia) => <Mia barberia={barberia} />}</ConBarberia>;
}

function Mia({ barberia }: { barberia: PanelBarberia }) {
  const [caja, reintentar] = useRecurso<MiCajaDatos>(`/barberias/${barberia.id}/caja/mia`);
  if (caja.estado === 'error') {
    return <AvisoError codigo={caja.codigo} reintentar={reintentar} />;
  }
  if (caja.estado === 'cargando') return <Cargando />;
  const { comision, vales, sin_descontar, pagos } = caja.datos;
  const dinero = (v: number) => pesos(v, barberia.moneda);
  const queda = comision - vales;

  const lista = (titulo: string, vacio: string, movimientos: Movimiento[]) => (
    <div className="space-y-2">
      <h2 className="text-xl">{titulo}</h2>
      {movimientos.length === 0 && <p className="text-suave">{vacio}</p>}
      {movimientos.map((m) => (
        <div key={m.id} className="tarjeta flex justify-between gap-3 p-4">
          <span className="min-w-0 break-words text-suave">
            {detalleDe(m, diaCorto(m.fecha), MEDIOS)}
          </span>
          <b className="tabular-nums">{dinero(m.valor)}</b>
        </div>
      ))}
    </div>
  );

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/panel`}>Inicio</Volver>
      <h1 className="text-3xl">Mi caja</h1>
      <div className="tarjeta space-y-1 p-4">
        <p className="text-sm text-suave">Por cobrar</p>
        <p className="font-titulo text-3xl font-extrabold tabular-nums">{dinero(queda)}</p>
        <p className="text-sm text-suave">
          {`Comisiones ${dinero(comision)} · Vales ${dinero(vales)}`}
        </p>
        {queda < 0 && (
          <p className="text-sm">
            Tus vales superan la comisión: la diferencia queda para después.
          </p>
        )}
      </div>
      {lista('Mis vales', 'No tienes vales pendientes.', sin_descontar)}
      {lista('Últimos pagos', 'Todavía no hay pagos.', pagos)}
    </section>
  );
}
