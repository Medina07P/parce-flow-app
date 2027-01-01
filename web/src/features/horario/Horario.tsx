import { useState } from 'react';
import { Navigate, useLocation, useParams } from 'react-router';
import type { Barbero, Jornada, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { COLORES } from '../equipo/colores';
import { ConBarberia } from '../panel/ConBarberia';
import { Semana } from './Semana';

const SEMANA_TIPICA: Jornada[] = [0, 1, 2, 3, 4, 5].map((dia) => ({
  dia,
  entrada: '09:00',
  salida: '19:00',
  descanso_desde: '13:00',
  descanso_hasta: '14:00',
}));

/** El horario de un barbero, para el dueño. */
export function Horario() {
  return <ConBarberia>{(barberia) => <DeUno barberia={barberia} />}</ConBarberia>;
}

function DeUno({ barberia: { id, slug, rol } }: { barberia: PanelBarberia }) {
  const { bid } = useParams();
  const [lista, reintentar] = useRecurso<Barbero[]>(`/barberias/${id}/barberos`);
  if (rol !== 'dueno') return <Navigate to={`/b/${slug}/horario`} replace />;
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  const barbero = lista.datos.find((b) => b.id === bid);
  if (!barbero) return <Navigate to={`/b/${slug}/barberos`} replace />;
  return <Editable key={barbero.id} barberia={id} slug={slug} inicial={barbero} />;
}

function Editable({
  barberia,
  slug,
  inicial,
}: {
  barberia: string;
  slug: string;
  inicial: Barbero;
}) {
  const { state } = useLocation() as { state: { aviso?: string } | null };
  const { enviar, enviando, error } = useEnvio();
  const [barbero, setBarbero] = useState(inicial);
  const [aviso, setAviso] = useState(state?.aviso);
  const ficha = `/b/${slug}/barberos/${barbero.id}`;

  async function llenar() {
    const guardado = await enviar<Barbero>(
      `/barberias/${barberia}/barberos/${barbero.id}/horario`,
      {
        metodo: 'PUT',
        cuerpo: { jornadas: SEMANA_TIPICA },
      },
    );
    if (guardado) {
      setBarbero(guardado);
      setAviso('Horario guardado.');
    }
  }

  const vacio = barbero.horario.length === 0;
  return (
    <section className="space-y-4">
      <Volver a={ficha}>{barbero.nombre}</Volver>
      <h1 className="text-3xl break-words">Horario de {barbero.nombre}</h1>
      <Hecho aviso={aviso} />
      {vacio ? (
        <>
          <p>Sin horario, {barbero.nombre} no recibe reservas.</p>
          <button
            type="button"
            className="boton-principal w-full flex-col gap-0 py-2 whitespace-normal"
            disabled={enviando}
            onClick={() => void llenar()}
          >
            Lunes a sábado, 9 a. m. a 7 p. m.
            <span className="block text-sm font-normal">Descanso de 1 a 2 p. m.</span>
          </button>
          <Mensaje error={error} />
          <p className="text-sm text-suave">Después ajustas cada día.</p>
        </>
      ) : (
        <p className="text-suave">Toca un día para cambiarlo.</p>
      )}
      <Semana
        jornadas={barbero.horario}
        color={COLORES[barbero.color]?.[1]}
        alTocar={(dia) => `${ficha}/horario/${dia}`}
      />
    </section>
  );
}

/** El horario propio, solo para leer: lo cambia el dueño. */
export function MiHorario() {
  return <ConBarberia>{(barberia) => <Propio barberia={barberia} />}</ConBarberia>;
}

function Propio({ barberia: { id, slug } }: { barberia: PanelBarberia }) {
  const [lista, reintentar] = useRecurso<Barbero[]>(`/barberias/${id}/barberos`);
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  const barbero = lista.datos.find((b) => b.es_mio);
  if (!barbero) return <Navigate to={`/b/${slug}/panel`} replace />;
  return (
    <section className="space-y-4">
      <Volver a={`/b/${slug}/mas`}>Más</Volver>
      <h1 className="text-3xl">Mi horario</h1>
      {barbero.horario.length === 0 ? (
        <p>Todavía no tienes horario. Lo pone el dueño.</p>
      ) : (
        <>
          <Semana jornadas={barbero.horario} color={COLORES[barbero.color]?.[1]} />
          <p className="text-sm text-suave">
            Lo cambia el dueño. Para faltar un día, pide un permiso.
          </p>
        </>
      )}
    </section>
  );
}
