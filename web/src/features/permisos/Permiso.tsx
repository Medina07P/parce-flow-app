import { CalendarDays, Check, CirclePause, X } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { Link, Navigate, useNavigate, useParams } from 'react-router';
import type { Barbero, PanelBarberia, Permiso as Datos } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Confirmar } from '../../componentes/Confirmar';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { EstadoPermiso } from './EstadoPermiso';
import { QuienFalta } from './QuienFalta';
import { cuando, momento } from './textos';
import { usePermisos } from './usePermisos';

export function Permiso() {
  return <ConBarberia>{(barberia) => <Traer barberia={barberia} />}</ConBarberia>;
}

function Traer({ barberia }: { barberia: PanelBarberia }) {
  const { pid } = useParams();
  const { datos, error, reintentar } = usePermisos(barberia.id);
  if (error) return <AvisoError codigo={error} reintentar={reintentar} />;
  if (!datos) return <Cargando />;
  const permiso = datos.permisos.find((p) => p.id === pid);
  if (!permiso) return <Navigate to={`/b/${barberia.slug}/permisos`} replace />;
  const barbero = datos.barberos.find((b) => b.id === permiso.barbero_id);
  return <Ver key={permiso.id} barberia={barberia} permiso={permiso} barbero={barbero} />;
}

/** Quién hizo qué y cuándo. */
function historia(p: Datos) {
  const quien = p.barbero ?? 'El barbero';
  if (p.pedido_por_dueno) {
    const pasos = [['El dueño lo registró', p.solicitado_en]];
    if (p.anulado_en) pasos.push(['El dueño lo anuló', p.anulado_en]);
    return pasos;
  }
  const pasos = [[`${quien} lo pidió`, p.solicitado_en]];
  if (p.respondido_en) {
    const hizo = p.estado === 'rechazado' ? 'rechazó' : 'aprobó';
    pasos.push([`El dueño lo ${hizo}`, p.respondido_en]);
  }
  if (p.anulado_en) {
    pasos.push([p.respondido_en ? 'El dueño lo anuló' : `${quien} lo retiró`, p.anulado_en]);
  }
  return pasos;
}

type Accion = 'aprobar' | 'rechazar' | 'anular' | 'retirar';

const HECHO: Record<Accion, string> = {
  aprobar: 'Permiso aprobado.',
  rechazar: 'Permiso rechazado.',
  anular: 'Permiso anulado.',
  retirar: 'Solicitud retirada.',
};

function Ver({
  barberia: { id, slug, rol },
  permiso: p,
  barbero,
}: {
  barberia: PanelBarberia;
  permiso: Datos;
  barbero?: Barbero;
}) {
  const navegar = useNavigate();
  const { enviar, enviando, error } = useEnvio();
  const [respuesta, setRespuesta] = useState('');
  const [confirmando, setConfirmando] = useState<'anular' | 'retirar' | null>(null);
  const lista = `/b/${slug}/permisos`;
  const dueno = rol === 'dueno';
  const porResponder = dueno && p.estado === 'pendiente';

  async function mandar(accion: Accion) {
    setConfirmando(null);
    const cambiado = await enviar<Datos>(`/barberias/${id}/permisos/${p.id}`, {
      metodo: 'PATCH',
      cuerpo: { accion, respuesta },
    });
    if (!cambiado) return;
    // Lo aprobado puede dejar citas por resolver.
    const destino = accion === 'aprobar' ? `${lista}/${p.id}/citas` : lista;
    navegar(destino, { state: { aviso: HECHO[accion] } });
  }

  function aprobar(evento: FormEvent) {
    evento.preventDefault();
    void mandar('aprobar');
  }

  return (
    <form className="space-y-4" onSubmit={aprobar}>
      <Volver a={lista}>{dueno ? 'Permisos' : 'Mis permisos'}</Volver>
      <div className="flex items-center gap-4 rounded-2xl border-2 border-texto bg-superficie p-4">
        <QuienFalta barbero={barbero} />
        <div className="min-w-0">
          <h1 className="text-2xl">{cuando(p)}</h1>
          <p className="text-suave">{p.barbero ?? 'Toda la barbería'}</p>
        </div>
      </div>
      <p>
        <EstadoPermiso estado={p.estado} />
      </p>
      {p.motivo && <p className="break-words">«{p.motivo}»</p>}
      {p.respuesta && <p className="break-words">Respuesta: «{p.respuesta}»</p>}
      <section className="space-y-1">
        <h2 className="text-xl">Historial</h2>
        <ul>
          {historia(p).map(([que, instante]) => (
            <li key={que} className="grid border-l-3 border-borde py-2 pl-3">
              <b>{que}</b>
              <span className="text-suave">{momento(instante)}</span>
            </li>
          ))}
        </ul>
      </section>
      {porResponder && (
        <label className="block font-bold">
          Respuesta (opcional)
          <textarea
            className="campo mt-1 py-2"
            rows={2}
            maxLength={200}
            value={respuesta}
            onChange={(e) => setRespuesta(e.target.value)}
          />
          {p.barbero && (
            <span className="block text-sm font-normal text-suave">
              {p.barbero} la ve junto con tu decisión.
            </span>
          )}
        </label>
      )}
      <Mensaje error={error} />
      {porResponder && (
        <>
          <button type="submit" className="boton-principal w-full" disabled={enviando}>
            <Check aria-hidden size={20} />
            Aprobar
          </button>
          <button
            type="button"
            className="boton boton-peligro w-full"
            disabled={enviando}
            onClick={() => void mandar('rechazar')}
          >
            <X aria-hidden size={20} />
            Rechazar
          </button>
          <p className="text-sm text-suave">
            Aprobar cierra ese tiempo en la agenda. No cancela citas por sí solo.
          </p>
        </>
      )}
      {dueno && p.estado === 'aprobado' && (
        <Link to={`${lista}/${p.id}/citas`} className="boton w-full">
          <CalendarDays aria-hidden size={18} />
          Ver citas afectadas
        </Link>
      )}
      {dueno && p.estado === 'aprobado' && (
        <div className="space-y-2 border-t-2 border-borde pt-4">
          <button
            type="button"
            className="boton boton-peligro w-full"
            disabled={enviando}
            onClick={() => setConfirmando('anular')}
          >
            <CirclePause aria-hidden size={20} />
            Anular permiso
          </button>
          <p className="text-sm text-suave">La agenda vuelve a abrirse. Queda en el historial.</p>
        </div>
      )}
      {!dueno && p.es_mio && p.estado === 'pendiente' && (
        <div className="border-t-2 border-borde pt-4">
          <button
            type="button"
            className="boton boton-peligro w-full"
            disabled={enviando}
            onClick={() => setConfirmando('retirar')}
          >
            <X aria-hidden size={20} />
            Retirar solicitud
          </button>
        </div>
      )}
      {confirmando === 'anular' && (
        <Confirmar
          titulo="¿Anular el permiso?"
          detalle="La agenda vuelve a abrirse en ese tiempo."
          si="Sí, anular"
          confirmar={() => void mandar('anular')}
          volver={() => setConfirmando(null)}
        />
      )}
      {confirmando === 'retirar' && (
        <Confirmar
          titulo="¿Retirar la solicitud?"
          detalle="El dueño ya no la tendrá que responder."
          si="Sí, retirar"
          confirmar={() => void mandar('retirar')}
          volver={() => setConfirmando(null)}
        />
      )}
    </form>
  );
}
