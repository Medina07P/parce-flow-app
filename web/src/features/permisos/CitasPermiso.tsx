import { CalendarDays, Check, CircleAlert, Clock, Users } from 'lucide-react';
import { useState } from 'react';
import { Link, Navigate, useLocation, useNavigate, useParams } from 'react-router';
import type { Barbero, CitaAgenda, PanelBarberia, Permiso } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Volver } from '../../componentes/Volver';
import { AvisarCambio } from '../agenda/AvisarCambio';
import { Banca } from '../agenda/Columna';
import { ConfirmarCancelar } from '../agenda/ConfirmarCancelar';
import { Marca } from '../agenda/InsigniaCita';
import { mensaje, mensajeCambio } from '../agenda/mensajes';
import { useCambiarCita } from '../agenda/useCambiarCita';
import { ConBarberia } from '../panel/ConBarberia';
import type { Resuelta } from './libres';
import { PasarCita } from './PasarCita';
import { cuando, diaLargo, fechaDeHoy } from './textos';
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
  const [citas, repetirCitas, recargarCitas] = useRecurso<CitaAgenda[]>(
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
    <Citas
      barberia={barberia}
      permiso={permiso}
      barberos={datos.barberos}
      citas={citas.datos}
      recargar={recargarCitas}
    />
  );
}

interface Props {
  barberia: PanelBarberia;
  permiso: Permiso;
  barberos: Barbero[];
  /** Las que el server dice que siguen dentro del permiso. */
  citas: CitaAgenda[];
  recargar: () => void;
}

/** Lo que viaja con la navegación para no perderse al ir a reprogramar. */
interface Llegada {
  aviso?: string;
  resueltas?: Resuelta[];
  /** La que se acaba de reprogramar, para avisarle. */
  movida?: CitaAgenda;
}

/** La lista puede ser de antes del cambio: solo sigue pendiente si quedó como se resolvió. */
const sigue = (cita: CitaAgenda, { cita: quedo }: Resuelta) =>
  quedo.estado !== 'cancelada' &&
  cita.id === quedo.id &&
  cita.barbero_id === quedo.barbero_id &&
  cita.fecha === quedo.fecha &&
  cita.hora === quedo.hora;

interface Fila {
  cita: CitaAgenda;
  /** Lo que se hizo; sin ello, está por resolver. */
  que?: string;
}

interface Abierta {
  cita: CitaAgenda;
  que: 'pasar' | 'cancelar';
}

function Citas({ barberia, permiso, barberos, citas, recargar }: Props) {
  const { pathname, state } = useLocation();
  const llegada = state as Llegada | null;
  const navegar = useNavigate();
  const [abierta, setAbierta] = useState<Abierta | null>(null);
  const [avisar, setAvisar] = useState(llegada?.movida);
  const [choque, setChoque] = useState('');
  const { cambiar, enviando, error, olvidar } = useCambiarCita(barberia.id);

  const resueltas = llegada?.resueltas ?? [];
  const hechas = resueltas.filter((r) => !citas.some((c) => sigue(c, r)));
  const pendientes = citas.filter((c) => !hechas.some((r) => r.cita.id === c.id));
  const cuandoEs = ({ cita }: Fila) => `${cita.fecha} ${cita.hora}`;
  const filas: Fila[] = [...pendientes.map((cita) => ({ cita })), ...hechas].sort((a, b) =>
    cuandoEs(a).localeCompare(cuandoEs(b)),
  );
  const variosDias = permiso.desde !== permiso.hasta;
  const porAvisar = avisar && mensajeCambio(avisar, barberia.nombre, fechaDeHoy());

  const abrir = (cita: CitaAgenda, que: Abierta['que']) => {
    olvidar();
    setChoque('');
    setAbierta({ cita, que });
  };
  const cerrar = () => {
    olvidar();
    setAbierta(null);
  };
  const quedo = (cita: CitaAgenda, que: string, aviso: string) => {
    setAbierta(null);
    const lista = [...resueltas.filter((r) => r.cita.id !== cita.id), { cita, que }];
    navegar(pathname, { replace: true, state: { aviso, resueltas: lista } });
  };
  const chocada = (texto: string) => {
    setAbierta(null);
    setChoque(texto);
    recargar();
  };
  const reprogramar = (cita: CitaAgenda) => ({
    a: `/b/${barberia.slug}/citas/${cita.id}?fecha=${cita.fecha}&permiso=${permiso.id}`,
    state: { resueltas },
  });

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/permisos`}>Permisos</Volver>
      <div className="space-y-1">
        <h1 className="text-3xl">Citas en el permiso</h1>
        <p className="break-words text-suave">
          {permiso.barbero ?? 'Toda la barbería'} · {cuando(permiso)}
        </p>
      </div>
      <Hecho aviso={llegada?.aviso} />
      {choque && (
        <p role="alert" className="flex gap-2 font-medium text-peligro">
          <CircleAlert aria-hidden size={18} className="mt-1 shrink-0" />
          {choque}
        </p>
      )}
      {filas.length === 0 ? (
        <p>Este permiso no toca ninguna cita.</p>
      ) : pendientes.length === 0 ? (
        <p className="flex gap-2.5 rounded-2xl border-2 border-current px-3.5 py-3 font-bold text-bien">
          <Check aria-hidden size={18} className="mt-0.5 shrink-0" />
          Todas quedaron resueltas.
        </p>
      ) : (
        <>
          <p>
            <Marca texto={`${pendientes.length} sin resolver`} Icono={Clock} color="insignia-aviso" />
          </p>
          <p className="text-sm text-suave">
            Aprobar no cancela nada. Lo que dejes sin resolver sigue en la agenda, marcado «En
            permiso».
          </p>
        </>
      )}
      {filas.length > 0 && (
        <ul className="border-t-2 border-borde">
          {filas.map(({ cita, que }) => (
            <li key={cita.id} className="space-y-2.5 border-b-2 border-borde py-3.5">
              <Resumida
                cita={cita}
                color={barberos.find((b) => b.id === cita.barbero_id)?.color ?? 0}
                conFecha={variosDias}
                que={que}
              />
              {que ? (
                <Avisar cita={cita} barberia={barberia.nombre} reprogramada={setAvisar} />
              ) : (
                <div className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,10rem),1fr))] gap-2">
                  <button
                    type="button"
                    className="boton-principal col-span-full"
                    onClick={() => abrir(cita, 'pasar')}
                  >
                    <Users aria-hidden size={18} />
                    Pasar a otro barbero
                  </button>
                  <Link to={reprogramar(cita).a} state={reprogramar(cita).state} className="boton">
                    <CalendarDays aria-hidden size={18} className="shrink-0" />
                    Reprogramar
                  </Link>
                  <button
                    type="button"
                    className="boton boton-peligro"
                    onClick={() => abrir(cita, 'cancelar')}
                  >
                    Cancelar
                  </button>
                </div>
              )}
            </li>
          ))}
        </ul>
      )}
      {abierta?.que === 'pasar' && (
        <PasarCita
          barberia={barberia}
          cita={abierta.cita}
          barberos={barberos}
          reprogramar={reprogramar(abierta.cita)}
          chocada={chocada}
          cerrar={cerrar}
          pasada={(cita, barbero) => {
            quedo(cita, `Pasó a ${barbero.nombre}`, `Cita pasada a ${barbero.nombre}`);
            if (cita.celular) setAvisar(cita);
          }}
        />
      )}
      {abierta?.que === 'cancelar' && (
        <ConfirmarCancelar
          cita={abierta.cita}
          enviando={enviando}
          error={error}
          cerrar={cerrar}
          confirmar={() =>
            void cambiar(abierta.cita, 'cancelada', (fallo) => {
              if (fallo.codigo === 'cita_cambio')
                chocada('Esa cita ya cambió. Así quedó la lista.');
            }).then((hecho) => {
              if (!hecho) return;
              quedo({ ...abierta.cita, estado: 'cancelada' }, 'Cancelada', hecho);
            })
          }
        />
      )}
      {porAvisar && (
        <AvisarCambio nombre={avisar.nombre} {...porAvisar} cerrar={() => setAvisar(undefined)} />
      )}
    </section>
  );
}

/** Lo que queda pendiente con el cliente de una cita ya resuelta. */
function Avisar({
  cita,
  barberia,
  reprogramada,
}: {
  cita: CitaAgenda;
  barberia: string;
  reprogramada: (cita: CitaAgenda) => void;
}) {
  if (!cita.celular) return null;
  const texto = 'Avisar por WhatsApp';
  const cancelada = cita.estado === 'cancelada' && mensaje(cita, barberia);
  return cancelada ? (
    <a className="boton w-full" href={cancelada.enlace} target="_blank" rel="noopener noreferrer">
      {texto}
    </a>
  ) : (
    <button type="button" className="boton w-full" onClick={() => reprogramada(cita)}>
      {texto}
    </button>
  );
}

/** La cita como se ve en la agenda: la banca de su barbero y de quién es. */
function Resumida({
  cita,
  color,
  conFecha,
  que,
}: {
  cita: CitaAgenda;
  color: number;
  conFecha: boolean;
  que?: string;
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
        {que && (
          <span className="mt-1 flex">
            <Marca texto={que} Icono={Check} color="text-bien" larga />
          </span>
        )}
      </span>
    </div>
  );
}
