import { Clock, MessageCircle } from 'lucide-react';
import { useState } from 'react';
import { Navigate } from 'react-router';
import { enlaceCita } from '../../api/enlace';
import type { Invitar, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { enlaceE164 } from '../../api/whatsapp';
import { Interruptor } from '../../componentes/campos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { diaLargo } from '../clientes/textos';

type Cliente = Invitar['clientes'][number];

const MOTIVO: Record<string, string> = {
  horario:
    'Solo se puede escribir de lunes a viernes de 7:00 a. m. a 7:00 p. m. y sábados de 8:00 a. m. a 3:00 p. m., sin festivos.',
  reciente: 'Ya recibió un aviso en los últimos 7 días.',
  enviado: 'Ya le escribiste.',
};

const resumen = ({ avisos_mes: a, reservaron_mes: r }: Invitar) =>
  `${a} ${a === 1 ? 'aviso' : 'avisos'} este mes; ${r} ${r === 1 ? 'reservó' : 'reservaron'} en los 3 días siguientes.`;

const mensaje = (barberia: PanelBarberia, c: Cliente) =>
  `Hola, ${c.nombre}. Te saludamos de ${barberia.nombre}. Ya casi es momento de tu próximo corte y nos gustaría atenderte. Elige la hora que mejor te quede: ${window.location.origin}/b/${barberia.slug}` +
  (c.codigo
    ? `\n\nSi prefieres no recibir estos mensajes, puedes desactivarlos aquí: ${enlaceCita(c.codigo)}`
    : '');

export function PorInvitar() {
  return (
    <ConBarberia>
      {(barberia) =>
        barberia.rol === 'dueno' ? (
          <Traer barberia={barberia} />
        ) : (
          <Navigate to={`/b/${barberia.slug}/panel`} replace />
        )
      }
    </ConBarberia>
  );
}

function Traer({ barberia }: { barberia: PanelBarberia }) {
  const [lista, reintentar] = useRecurso<Invitar>(`/barberias/${barberia.id}/volver`);
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  if (lista.estado === 'cargando') return <Cargando />;
  return <Pantalla barberia={barberia} inicial={lista.datos} />;
}

function Pantalla({ barberia, inicial }: { barberia: PanelBarberia; inicial: Invitar }) {
  const { enviar, enviando, error } = useEnvio();
  const [datos, setDatos] = useState(inicial);
  const [quitando, setQuitando] = useState<Cliente | null>(null);
  const ruta = `/barberias/${barberia.id}/volver`;

  async function mandar(cola: string, metodo: 'PUT' | 'POST' | 'DELETE', cuerpo?: unknown) {
    const nuevo = await enviar<Invitar>(ruta + cola, { metodo, cuerpo });
    if (nuevo) setDatos(nuevo);
    setQuitando(null);
  }

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      <h1 className="text-3xl">Por invitar</h1>
      <Interruptor
        titulo="Recordatorios para volver"
        ayuda="Avisa a quienes lo autorizaron cuando les toca volver."
        activo={datos.activo}
        cambiar={(activo) => void mandar('', 'PUT', { activo })}
      />
      <Mensaje error={error} />
      {datos.avisos_mes > 0 && <p className="text-suave">{resumen(datos)}</p>}
      {!datos.activo ? (
        <p>Están apagados: no sale ningún aviso.</p>
      ) : datos.clientes.length === 0 ? (
        <p>Nadie por invitar por ahora.</p>
      ) : (
        <>
          {/* El horario bloquea a todos a la vez: se explica una sola vez. */}
          {datos.clientes.some((c) => c.bloqueo === 'horario') && (
            <p className="flex gap-2 text-alerta">
              <Clock aria-hidden size={18} className="mt-1 shrink-0" />
              {MOTIVO.horario}
            </p>
          )}
          <ul className="space-y-3">
            {datos.clientes.map((c) => (
              <li key={c.id} className="tarjeta space-y-2 p-4">
                <p id={`invitar-${c.id}`} className="font-bold break-words">
                  {c.nombre}
                </p>
                <p className="text-sm text-suave">
                  Última visita: {diaLargo(c.ultima_visita)}. Cada {c.cada_dias} días.
                </p>
                {c.bloqueo ? (
                  <>
                    <button
                      type="button"
                      className="boton w-full"
                      aria-describedby={`invitar-${c.id}`}
                      disabled
                    >
                      <MessageCircle aria-hidden size={18} />
                      Escribir
                    </button>
                    {c.bloqueo !== 'horario' && (
                      <p className="text-sm text-suave">{MOTIVO[c.bloqueo]}</p>
                    )}
                  </>
                ) : (
                  <a
                    className="boton boton-principal w-full"
                    href={enlaceE164(c.celular, mensaje(barberia, c))}
                    target="_blank"
                    rel="noopener noreferrer"
                    aria-describedby={`invitar-${c.id}`}
                    onClick={() => void mandar(`/${c.id}`, 'POST')}
                  >
                    <MessageCircle aria-hidden size={18} />
                    Escribir
                  </a>
                )}
                <button
                  type="button"
                  className="min-h-11 text-sm text-suave underline"
                  onClick={() => setQuitando(c)}
                >
                  Quitar recordatorios
                </button>
              </li>
            ))}
          </ul>
        </>
      )}
      {quitando && (
        <Hoja
          titulo={`¿Quitar los recordatorios de ${quitando.nombre}?`}
          cerrar={() => setQuitando(null)}
        >
          <h2 className="text-xl">¿Quitar los recordatorios de {quitando.nombre}?</h2>
          <p>Hazlo si te lo pidió. Solo esa persona puede volver a activarlos.</p>
          <button
            type="button"
            className="boton boton-peligro w-full"
            disabled={enviando}
            onClick={() => void mandar(`/${quitando.id}`, 'DELETE')}
          >
            Sí, quitar
          </button>
          <button
            type="button"
            data-foco
            className="boton w-full"
            onClick={() => setQuitando(null)}
          >
            No, dejarlos
          </button>
        </Hoja>
      )}
    </section>
  );
}
