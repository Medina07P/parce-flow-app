import { ChevronLeft, ChevronRight } from 'lucide-react';
import { useSearchParams } from 'react-router';
import type { PanelBarberia, Reporte } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Volver } from '../../componentes/Volver';
import { otroDia } from '../agenda/textos';
import { ConBarberia } from '../panel/ConBarberia';
import { pesos } from '../reserva/textos';
import { comparado, type Periodo, tituloPeriodo } from './textos';

export function Reportes() {
  return <ConBarberia>{(barberia) => <Periodos barberia={barberia} />}</ConBarberia>;
}

function Periodos({ barberia }: { barberia: PanelBarberia }) {
  const [busqueda, setBusqueda] = useSearchParams();
  const periodo: Periodo = busqueda.get('periodo') === 'mes' ? 'mes' : 'semana';
  const fecha = busqueda.get('fecha');
  const ruta = `/barberias/${barberia.id}/reportes?periodo=${periodo}${fecha ? `&fecha=${fecha}` : ''}`;
  const ir = (nuevo: Periodo, dia?: string) =>
    setBusqueda({ periodo: nuevo, ...(dia && { fecha: dia }) }, { replace: true });

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      <h1 className="text-3xl">{barberia.rol === 'dueno' ? 'Reportes' : 'Mis ingresos'}</h1>
      <div className="grid grid-cols-2 gap-2">
        {(['semana', 'mes'] as const).map((p) => (
          <button
            key={p}
            type="button"
            aria-pressed={p === periodo}
            className="boton aria-pressed:border-texto aria-pressed:bg-texto aria-pressed:text-fondo"
            onClick={() => ir(p)}
          >
            {p === 'semana' ? 'Semana' : 'Mes'}
          </button>
        ))}
      </div>
      <Cifras key={ruta} ruta={ruta} periodo={periodo} barberia={barberia} ir={(dia) => ir(periodo, dia)} />
    </section>
  );
}

function Cifras({
  ruta,
  periodo,
  barberia: { moneda },
  ir,
}: {
  ruta: string;
  periodo: Periodo;
  barberia: PanelBarberia;
  ir: (dia: string) => void;
}) {
  const [reporte, reintentar] = useRecurso<Reporte>(ruta);
  if (reporte.estado === 'error') {
    return <AvisoError codigo={reporte.codigo} reintentar={reintentar} />;
  }
  if (reporte.estado === 'cargando') return <Cargando />;
  const { desde, hasta, en_curso, total, barberos } = reporte.datos;

  const detalle = (c: Reporte['total']) => (
    <>
      <p className="text-sm text-suave">
        {`${c.citas} ${c.citas === 1 ? 'cita atendida' : 'citas atendidas'}`}
      </p>
      {c.variacion != null && (
        <p className="text-sm font-bold">{comparado(c.variacion, periodo, en_curso)}</p>
      )}
    </>
  );

  return (
    <>
      <div className="flex items-center gap-2">
        <button
          type="button"
          aria-label="Anterior"
          className="boton w-12 shrink-0 rounded-full px-0"
          onClick={() => ir(otroDia(desde, -1))}
        >
          <ChevronLeft aria-hidden />
        </button>
        <h2 className="min-w-0 flex-1 text-center text-xl">{tituloPeriodo(periodo, desde, hasta)}</h2>
        <button
          type="button"
          aria-label="Siguiente"
          className="boton w-12 shrink-0 rounded-full px-0"
          disabled={en_curso}
          onClick={() => ir(otroDia(hasta, 1))}
        >
          <ChevronRight aria-hidden />
        </button>
      </div>
      <div className="tarjeta space-y-1 p-4">
        <p className="text-sm text-suave">Cobrado</p>
        <p className="font-titulo text-3xl font-extrabold tabular-nums">{pesos(total.total, moneda)}</p>
        {detalle(total)}
        {en_curso && total.variacion != null && (
          <p className="text-sm text-suave">Comparado hasta el mismo día.</p>
        )}
      </div>
      {barberos.length > 0 && (
        <ul className="space-y-2">
          {barberos.map((b) => (
            <li key={b.id} className="tarjeta space-y-1 p-4">
              <p className="flex justify-between gap-3">
                <b className="min-w-0 break-words">{b.nombre}</b>
                <b className="tabular-nums">{pesos(b.cifras.total, moneda)}</b>
              </p>
              {detalle(b.cifras)}
            </li>
          ))}
        </ul>
      )}
    </>
  );
}
