import { ChevronLeft, ChevronRight, Plus, SlidersHorizontal } from 'lucide-react';
import { useState } from 'react';
import { Link, Navigate, useSearchParams } from 'react-router';
import type { AjustesCajaDatos, DiaCaja, Medio, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { otroDia, tituloDia } from '../agenda/textos';
import { hora12 } from '../horario/horas';
import { ConBarberia } from '../panel/ConBarberia';
import { pesos } from '../reserva/textos';
import { Barberos } from './Barberos';
import { BotonesMedio } from './BotonesMedio';
import { HojaPagar } from './HojaPagar';
import { HojaSalida } from './HojaSalida';
import { MEDIOS } from './medios';
import { Movimientos } from './Movimientos';

export function Caja() {
  return (
    <ConBarberia>
      {(barberia) =>
        barberia.rol === 'dueno' ? (
          <SiEstaEncendida barberia={barberia} />
        ) : (
          <Navigate to={`/b/${barberia.slug}/panel`} replace />
        )
      }
    </ConBarberia>
  );
}

function SiEstaEncendida({ barberia }: { barberia: PanelBarberia }) {
  const [caja, reintentar] = useRecurso<AjustesCajaDatos>(`/barberias/${barberia.id}/caja`);
  if (caja.estado === 'error') {
    return <AvisoError codigo={caja.codigo} reintentar={reintentar} />;
  }
  if (caja.estado === 'cargando') return <Cargando />;
  if (!caja.datos.activa) return <Navigate to={`/b/${barberia.slug}/caja/ajustes`} replace />;
  return <Dia barberia={barberia} />;
}

function Dia({ barberia }: { barberia: PanelBarberia }) {
  const [busqueda, setBusqueda] = useSearchParams();
  const pedida = busqueda.get('fecha');
  const [dia, reintentar, recargar] = useRecurso<DiaCaja>(
    `/barberias/${barberia.id}/caja/dia${pedida ? `?fecha=${pedida}` : ''}`,
  );
  const { enviar, enviando, error } = useEnvio();
  const [hoja, setHoja] = useState<'vale' | 'gasto' | { pagar: string } | null>(null);
  const [aviso, setAviso] = useState('');

  if (dia.estado === 'error') {
    return <AvisoError codigo={dia.codigo} reintentar={reintentar} />;
  }
  if (dia.estado === 'cargando') return <Cargando />;
  const datos = dia.datos;
  const fecha = pedida ?? datos.hoy;
  const ir = (nueva: string) =>
    setBusqueda(nueva === datos.hoy ? {} : { fecha: nueva }, { replace: true });
  const dinero = (valor: number) => pesos(valor, barberia.moneda);
  const hecho = (texto: string) => {
    setHoja(null);
    setAviso(texto);
    recargar();
  };
  const porPagar =
    typeof hoja === 'object' && hoja
      ? datos.pendientes.find((p) => p.barbero_id === hoja.pagar)
      : undefined;

  async function anotar(cita: string, medio: Medio) {
    const quedo = await enviar(`/barberias/${barberia.id}/citas/${cita}/pago`, {
      metodo: 'PUT',
      cuerpo: { medio },
    });
    if (quedo) recargar();
  }

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      <div className="flex items-center justify-between gap-3">
        <h1 className="text-3xl">Caja</h1>
        <Link to={`/b/${barberia.slug}/caja/ajustes`} className="boton">
          <SlidersHorizontal aria-hidden size={18} />
          Ajustes
        </Link>
      </div>
      <div className="flex items-center gap-2">
        <button
          type="button"
          aria-label="Día anterior"
          className="boton w-12 shrink-0 rounded-full px-0"
          onClick={() => ir(otroDia(fecha, -1))}
        >
          <ChevronLeft aria-hidden />
        </button>
        <h2 className="min-w-0 flex-1 text-center text-xl">{tituloDia(fecha, datos.hoy)}</h2>
        <button
          type="button"
          aria-label="Día siguiente"
          className="boton w-12 shrink-0 rounded-full px-0"
          disabled={fecha >= datos.hoy}
          onClick={() => ir(otroDia(fecha, 1))}
        >
          <ChevronRight aria-hidden />
        </button>
      </div>
      {datos.fecha !== fecha ? (
        <Cargando />
      ) : (
        <>
          <div className="tarjeta space-y-2 p-4">
            <p className="text-sm text-suave">Entró</p>
            <p className="font-titulo text-3xl font-extrabold tabular-nums">
              {dinero(datos.total)}
            </p>
            <dl className="space-y-1">
              {MEDIOS.map(([medio, nombre]) => (
                <div key={medio} className="flex justify-between gap-3">
                  <dt className="text-suave">{nombre}</dt>
                  <dd className="font-bold tabular-nums">{dinero(datos.medios[medio])}</dd>
                </div>
              ))}
            </dl>
          </div>
          <Efectivo key={datos.fecha} esperado={datos.efectivo_esperado} dinero={dinero} />
          <Hecho aviso={aviso} />
          {datos.fecha === datos.hoy && (
            <div className="grid grid-cols-2 gap-2">
              <button type="button" className="boton" onClick={() => setHoja('vale')}>
                <Plus aria-hidden size={18} />
                Vale
              </button>
              <button type="button" className="boton" onClick={() => setHoja('gasto')}>
                <Plus aria-hidden size={18} />
                Gasto
              </button>
            </div>
          )}
          <Barberos
            datos={datos}
            dinero={dinero}
            pagar={(barbero) => setHoja({ pagar: barbero })}
          />
          {datos.sin_anotar.length > 0 && (
            <div className="space-y-2">
              <h2 className="text-xl">Sin anotar cómo pagaron</h2>
              <Mensaje error={error} />
              {datos.sin_anotar.map((c) => (
                <div key={c.cita_id} className="tarjeta space-y-2 p-4">
                  <p className="flex justify-between gap-3">
                    <span className="min-w-0 break-words">
                      <b>{`${c.nombre} ${c.apellido}`.trim()}</b>
                      <span className="block text-sm text-suave">
                        {`${hora12(c.hora)} · ${c.servicio} · ${c.barbero}`}
                      </span>
                    </span>
                    <b className="tabular-nums">{dinero(c.precio)}</b>
                  </p>
                  <BotonesMedio ocupado={enviando} elegir={(m) => void anotar(c.cita_id, m)} />
                </div>
              ))}
            </div>
          )}
          <Movimientos
            barberia={barberia.id}
            lista={datos.movimientos}
            dinero={dinero}
            hecho={hecho}
          />
        </>
      )}
      {(hoja === 'vale' || hoja === 'gasto') && (
        <HojaSalida barberia={barberia.id} tipo={hoja} cerrar={() => setHoja(null)} hecho={hecho} />
      )}
      {porPagar && (
        <HojaPagar
          barberia={barberia.id}
          pendiente={porPagar}
          dinero={dinero}
          cerrar={() => setHoja(null)}
          hecho={hecho}
          recargar={recargar}
        />
      )}
    </section>
  );
}

/** Compara lo contado con lo esperado; no guarda nada. */
function Efectivo({ esperado, dinero }: { esperado: number; dinero: (v: number) => string }) {
  const [abierto, setAbierto] = useState(false);
  const [contado, setContado] = useState('');
  const diferencia = Number(contado) - esperado;
  return (
    <div className="tarjeta space-y-2 p-4">
      <div className="flex items-center justify-between gap-3">
        <div>
          <p className="text-sm text-suave">Efectivo que debería haber</p>
          <p className="font-titulo text-2xl font-extrabold tabular-nums">{dinero(esperado)}</p>
        </div>
        {!abierto && (
          <button type="button" className="boton" onClick={() => setAbierto(true)}>
            Contar
          </button>
        )}
      </div>
      {abierto && (
        <>
          <label className="block font-bold">
            Efectivo contado
            <input
              className="campo mt-1"
              type="number"
              inputMode="numeric"
              min={0}
              value={contado}
              onChange={(e) => setContado(e.target.value)}
            />
          </label>
          {contado !== '' && (
            <p
              role="status"
              className={`font-bold ${diferencia < 0 ? 'text-peligro' : 'text-bien'}`}
            >
              {diferencia === 0
                ? 'Cuadra exacto.'
                : `${diferencia < 0 ? 'Faltan' : 'Sobran'} ${dinero(Math.abs(diferencia))}`}
            </p>
          )}
        </>
      )}
    </div>
  );
}
