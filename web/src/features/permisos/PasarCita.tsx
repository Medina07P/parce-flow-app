import { X } from 'lucide-react';
import { useRef } from 'react';
import { Link } from 'react-router';
import { claveNueva } from '../../api/clave';
import type {
  Barbero,
  CitaAgenda,
  DiaAgenda,
  PanelBarberia,
  PeticionMover,
  Servicio,
} from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { Punto } from '../agenda/Columna';
import { serviciosDe } from '../agenda/textos';
import { hora12 } from '../horario/horas';
import { libres } from './libres';
import { diaCerca, diaLargo } from './textos';

/** Lo que el server dice cuando la cita o el día cambiaron con la hoja abierta. */
const CHOQUES: Record<string, string> = {
  cita_cambio: 'Esa cita ya cambió. Así quedó la lista.',
  franja_ocupada: 'Alguien acaba de tomar esa hora. Vuelve a elegir.',
  fuera_de_horario: 'Esa hora quedó fuera del horario de ese barbero. Vuelve a elegir.',
};

interface Props {
  barberia: PanelBarberia;
  cita: CitaAgenda;
  barberos: Barbero[];
  /** La pantalla para moverla de hora, con lo que debe llevar. */
  reprogramar: { a: string; state: unknown };
  pasada: (cita: CitaAgenda, barbero: Barbero) => void;
  chocada: (texto: string) => void;
  cerrar: () => void;
}

/** A quién puede pasar la cita sin cambiar de día ni de hora. */
export function PasarCita({ barberia, cita, barberos, reprogramar, ...al }: Props) {
  const [dia, repetirDia] = useRecurso<DiaAgenda>(
    `/barberias/${barberia.id}/agenda?fecha=${cita.fecha}`,
  );
  const [servicios, repetirServicios] = useRecurso<Servicio[]>(
    `/barberias/${barberia.id}/servicios`,
  );
  const { enviar, enviando, error } = useEnvio();
  const claves = useRef(new Map<string, string>());

  async function pasar(barbero: Barbero) {
    const cuerpo: PeticionMover = {
      barbero_id: barbero.id,
      servicios: serviciosDe(cita).map((s) => s.id),
      fecha: cita.fecha,
      hora: cita.hora,
      fuera_de_horario: false,
      visto: {
        estado: cita.estado,
        barbero_id: cita.barbero_id,
        fecha: cita.fecha,
        hora: cita.hora,
      },
    };
    // Reintentar con el mismo barbero repite la clave.
    const clave = claves.current.get(barbero.id) ?? claveNueva();
    claves.current.set(barbero.id, clave);
    const quedo = await enviar<CitaAgenda>(
      `/barberias/${barberia.id}/citas/${cita.id}`,
      { metodo: 'PUT', cuerpo, cabeceras: { 'Idempotency-Key': clave } },
      (fallo) => CHOQUES[fallo.codigo] && al.chocada(CHOQUES[fallo.codigo]),
    );
    if (quedo) al.pasada(quedo, barbero);
  }

  function contenido() {
    if (dia.estado === 'error') return <AvisoError codigo={dia.codigo} reintentar={repetirDia} />;
    if (servicios.estado === 'error') {
      return <AvisoError codigo={servicios.codigo} reintentar={repetirServicios} />;
    }
    if (dia.estado === 'cargando' || servicios.estado === 'cargando') return <Cargando />;
    // Un servicio que ya no se ofrece no se le puede dar a otro.
    const activo = serviciosDe(cita).every((elegido) =>
      servicios.datos.some((s) => s.id === elegido.id && s.activo),
    );
    const otros = activo ? libres(cita, barberos, dia.datos) : [];
    if (!otros.length) {
      return (
        <>
          <p>Nadie que haga {cita.servicio.toLowerCase()} está libre a esa hora.</p>
          <Link to={reprogramar.a} state={reprogramar.state} className="boton-principal w-full">
            Reprogramar
          </Link>
        </>
      );
    }
    return otros.map((b) => (
      <button
        key={b.id}
        type="button"
        className="boton min-h-16 w-full justify-start gap-3 py-2 text-left whitespace-normal"
        disabled={enviando}
        onClick={() => void pasar(b)}
      >
        <Punto color={b.color} />
        <span className="min-w-0 break-words">
          {b.nombre}
          <span className="block text-sm font-normal text-suave">
            Libre a esa hora. Mismo precio y duración.
          </span>
        </span>
      </button>
    ));
  }

  const cuando =
    dia.estado === 'listo' ? diaCerca(cita.fecha, dia.datos.hoy) : diaLargo(cita.fecha);
  return (
    <Hoja titulo="Pasar a otro barbero" cerrar={al.cerrar}>
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0 space-y-1">
          <h2 className="text-xl">Pasar a otro barbero</h2>
          <p className="break-words text-suave">
            {`${cita.nombre} ${cita.apellido} · ${cuando[0].toUpperCase()}${cuando.slice(1)}, ${hora12(cita.hora)}`}
          </p>
        </div>
        <button
          type="button"
          data-foco
          aria-label="Cerrar"
          className="boton size-11 min-h-11 shrink-0 px-0"
          onClick={al.cerrar}
        >
          <X aria-hidden size={20} />
        </button>
      </div>
      <Mensaje error={error && !CHOQUES[error.codigo] ? error : null} />
      {contenido()}
    </Hoja>
  );
}
