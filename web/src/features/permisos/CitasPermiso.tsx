import { Clock } from 'lucide-react';
import { Navigate, useLocation, useParams } from 'react-router';
import type { Barbero, CitaAgenda, PanelBarberia, Permiso } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Volver } from '../../componentes/Volver';
import { Banca } from '../agenda/Columna';
import { Marca } from '../agenda/InsigniaCita';
import { ConBarberia } from '../panel/ConBarberia';
import { cuando, diaLargo } from './textos';
import { usePermisos } from './usePermisos';

export function CitasPermiso() {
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
  const { pid } = useParams();
  const { datos, error, reintentar } = usePermisos(barberia.id);
  const [citas, repetirCitas] = useRecurso<CitaAgenda[]>(
    `/barberias/${barberia.id}/permisos/${pid}/citas`,
  );
  if (error) return <AvisoError codigo={error} reintentar={reintentar} />;
  if (citas.estado === 'error') {
    return <AvisoError codigo={citas.codigo} reintentar={repetirCitas} />;
  }
  if (!datos || citas.estado === 'cargando') return <Cargando />;
  const permiso = datos.permisos.find((p) => p.id === pid);
  if (!permiso) return <Navigate to={`/b/${barberia.slug}/permisos`} replace />;
  return (
    <Citas barberia={barberia} permiso={permiso} barberos={datos.barberos} citas={citas.datos} />
  );
}

interface Props {
  barberia: PanelBarberia;
  permiso: Permiso;
  barberos: Barbero[];
  /** Las que siguen por resolver. */
  citas: CitaAgenda[];
}

function Citas({ barberia: { slug }, permiso, barberos, citas }: Props) {
  const { state } = useLocation() as { state: { aviso?: string } | null };
  const variosDias = permiso.desde !== permiso.hasta;
  return (
    <section className="space-y-4">
      <Volver a={`/b/${slug}/permisos`}>Permisos</Volver>
      <div className="space-y-1">
        <h1 className="text-3xl">Citas en el permiso</h1>
        <p className="break-words text-suave">
          {permiso.barbero ?? 'Toda la barbería'} · {cuando(permiso)}
        </p>
      </div>
      <Hecho aviso={state?.aviso} />
      {citas.length === 0 ? (
        <p>Este permiso no toca ninguna cita.</p>
      ) : (
        <>
          <p>
            <Marca texto={`${citas.length} sin resolver`} Icono={Clock} color="text-alerta" />
          </p>
          <p className="text-sm text-suave">
            Aprobar no cancela nada. Lo que dejes sin resolver sigue en la agenda, marcado «En
            permiso».
          </p>
          <ul className="border-t-2 border-borde">
            {citas.map((cita) => (
              <li key={cita.id} className="space-y-2.5 border-b-2 border-borde py-3.5">
                <Resumida
                  cita={cita}
                  color={barberos.find((b) => b.id === cita.barbero_id)?.color ?? 0}
                  conFecha={variosDias}
                />
              </li>
            ))}
          </ul>
        </>
      )}
    </section>
  );
}

/** La cita como se ve en la agenda: la banca de su barbero y de quién es. */
function Resumida({
  cita,
  color,
  conFecha,
}: {
  cita: CitaAgenda;
  color: number;
  conFecha: boolean;
}) {
  return (
    <div className="flex min-h-14 items-stretch gap-3">
      <Banca hora={cita.hora} color={color} />
      <span className="flex min-w-0 flex-1 flex-col justify-center">
        <b className="font-titulo text-[1.05rem] leading-tight font-extrabold break-words">
          {cita.nombre} {cita.apellido}
        </b>
        <span className="text-sm break-words text-suave">
          {cita.servicio}, {cita.duracion_min} min
        </span>
        {conFecha && <span className="text-sm font-bold">{diaLargo(cita.fecha)}</span>}
      </span>
    </div>
  );
}
