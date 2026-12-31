import { CircleCheck, Lock, MessageCircle } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { useLocation, useParams } from 'react-router';
import type { DetalleBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Iniciales } from '../../componentes/Iniciales';
import { Insignia } from '../../componentes/Insignia';
import { Confirmar } from '../../componentes/Confirmar';
import { Duenos } from './Duenos';
import { corta, dinero, larga, masDias } from './formato';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from './Nueva';
import { Pago } from './Pago';
import { PASOS } from './pasos';

const DIAS_DE_GRACIA = 5;
const MEDIOS: Record<string, string> = {
  nequi: 'Nequi',
  transferencia: 'Transferencia',
  efectivo: 'Efectivo',
  otro: 'Otro',
};

function nota({ estado, paga_hasta }: DetalleBarberia) {
  switch (estado) {
    case 'al_dia':
      return 'Recibe reservas y el equipo puede entrar.';
    case 'en_gracia':
      return `Recibe reservas hasta el ${larga(masDias(paga_hasta, DIAS_DE_GRACIA))}.`;
    case 'vencida':
      return 'No recibe reservas. El equipo todavía puede entrar.';
    case 'suspendida':
      return 'No recibe reservas y el equipo no puede entrar.';
  }
}

export function Detalle() {
  const { id = '' } = useParams();
  const [recurso, reintentar] = useRecurso<DetalleBarberia>(`/admin/barberias/${id}`);
  if (recurso.estado === 'cargando') return <Cargando />;
  if (recurso.estado === 'error') {
    return <AvisoError codigo={recurso.codigo} reintentar={reintentar} />;
  }
  return <Ficha key={id} inicial={recurso.datos} />;
}

function Ficha({ inicial }: { inicial: DetalleBarberia }) {
  const { state } = useLocation() as { state: { aviso?: string } | null };
  const [barberia, setBarberia] = useState(inicial);
  const [aviso, setAviso] = useState(state?.aviso ?? '');
  const [abierto, setAbierto] = useState<'pago' | 'fecha' | 'suspender' | null>(null);
  const [fecha, setFecha] = useState(inicial.paga_hasta);
  const { enviar, enviando, error } = useEnvio();
  const suspendida = barberia.estado === 'suspendida';

  function cambiada(detalle: DetalleBarberia, mensaje = '') {
    setBarberia(detalle);
    setAviso(mensaje);
    setAbierto(null);
  }

  async function cambiar(cuerpo: object, mensaje: string) {
    setAbierto(null);
    const detalle = await enviar<DetalleBarberia>(`/admin/barberias/${barberia.id}`, {
      metodo: 'PATCH',
      cuerpo,
    });
    if (detalle) cambiada(detalle, mensaje);
  }

  function guardarFecha(evento: FormEvent) {
    evento.preventDefault();
    void cambiar({ paga_hasta: fecha }, 'Fecha guardada.');
  }

  return (
    <section className="space-y-4">
      <Volver />
      <div className="tarjeta flex items-center gap-4 p-4">
        <Iniciales nombre={barberia.nombre} />
        <div className="min-w-0">
          <h1 className="text-2xl">{barberia.nombre}</h1>
          <p className="break-all text-suave">parceflow.com/b/{barberia.slug}</p>
        </div>
      </div>
      {aviso && (
        <p role="status" className="flex items-center gap-2 font-bold text-bien">
          <CircleCheck aria-hidden size={20} className="shrink-0" />
          {aviso}
        </p>
      )}
      <Insignia estado={barberia.estado} />
      <p>{nota(barberia)}</p>
      {barberia.paso && <p className="font-bold">{PASOS[barberia.paso]}</p>}
      {barberia.celular && (
        <a
          className="boton w-full"
          href={`https://wa.me/57${barberia.celular}`}
          target="_blank"
          rel="noopener noreferrer"
        >
          <MessageCircle aria-hidden size={18} />
          Escribir al {barberia.celular}
        </a>
      )}
      <Mensaje error={error} />

      {abierto === 'pago' ? (
        <Pago
          barberia={barberia}
          guardado={(d) => cambiada(d, `Pago guardado. Paga hasta el ${larga(d.paga_hasta)}.`)}
          descartar={() => setAbierto(null)}
        />
      ) : (
        <button
          type="button"
          className="boton-principal w-full"
          onClick={() => setAbierto('pago')}
        >
          Registrar pago
        </button>
      )}

      {abierto === 'fecha' ? (
        <form
          aria-label="Cambiar fecha"
          className="tarjeta space-y-3 p-4"
          onSubmit={guardarFecha}
        >
          <label className="block font-bold">
            Paga hasta
            <input
              className="campo mt-1"
              type="date"
              required
              value={fecha}
              onChange={(e) => setFecha(e.target.value)}
            />
          </label>
          <button type="submit" className="boton-principal w-full" disabled={enviando}>
            Guardar fecha
          </button>
          <button type="button" className="boton w-full" onClick={() => setAbierto(null)}>
            Descartar
          </button>
        </form>
      ) : (
        <div className="flex items-center justify-between gap-2 border-t border-borde py-2">
          <p>
            <span className="block text-sm text-suave">Paga hasta</span>
            <b>{larga(barberia.paga_hasta)}</b>
          </p>
          <button
            type="button"
            className="boton"
            onClick={() => {
              setFecha(barberia.paga_hasta);
              setAbierto('fecha');
            }}
          >
            Cambiar fecha
          </button>
        </div>
      )}

      <section aria-label="Pagos" className="space-y-3 border-t border-borde pt-5">
        <h2 className="text-xl">Pagos</h2>
        {barberia.pagos.length === 0 ? (
          <p className="text-suave">Todavía no hay pagos. El primero que registres aparece aquí.</p>
        ) : (
          <ul>
            {barberia.pagos.map((p, i) => (
              <li
                key={i}
                className="flex items-center justify-between gap-2 border-t border-borde py-2"
              >
                <p>
                  <b className="block tabular-nums">{dinero(p.valor, p.moneda)}</b>
                  <span className="text-sm text-suave">
                    {larga(p.fecha)} · {MEDIOS[p.medio] ?? p.medio}
                  </span>
                </p>
                <span className="text-sm text-suave">hasta {corta(p.paga_hasta)}</span>
              </li>
            ))}
          </ul>
        )}
      </section>

      <Duenos barberia={barberia} cambiada={cambiada} />

      <div className="border-t border-borde pt-5">
        {suspendida ? (
          <button
            type="button"
            className="boton-principal w-full"
            disabled={enviando}
            onClick={() => void cambiar({ suspendida: false }, 'Barbería reactivada.')}
          >
            Reactivar barbería
          </button>
        ) : (
          <button
            type="button"
            className="boton boton-peligro w-full"
            disabled={enviando}
            onClick={() => setAbierto('suspender')}
          >
            <Lock aria-hidden size={18} />
            Suspender barbería
          </button>
        )}
      </div>
      {abierto === 'suspender' && (
        <Confirmar
          titulo="¿Suspender esta barbería?"
          detalle="Deja de recibir reservas y su equipo no podrá entrar. Sus datos se conservan y puedes reactivarla."
          si="Sí, suspender"
          confirmar={() => void cambiar({ suspendida: true }, 'Barbería suspendida.')}
          volver={() => setAbierto(null)}
        />
      )}
    </section>
  );
}
