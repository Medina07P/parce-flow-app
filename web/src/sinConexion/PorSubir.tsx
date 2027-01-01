import { CircleAlert, CloudUpload } from 'lucide-react';
import { useState } from 'react';
import { Link } from 'react-router';
import { Confirmar } from '../componentes/Confirmar';
import { tituloDia } from '../features/agenda/textos';
import { hora12 } from '../features/horario/horas';
import { descartar, useCola, type Pendiente } from './cola';
import { hoyLocal } from './copias';

const MOTIVOS: Record<string, string> = {
  franja_ocupada: 'Esa hora ya la tomaron.',
  fuera_de_horario: 'Esa hora quedó fuera del horario.',
  cita_cambio: 'La cita ya había cambiado.',
  sin_permiso: 'Ya no tienes permiso para este cambio.',
  dato_no_valido: 'El servicio, el barbero o la fecha ya no sirven.',
};

const QUE: Record<string, string> = {
  completada: 'Atendida',
  no_asistio: 'No asistió',
  confirmada: 'Deshacer',
};

/** Cuánto falta por subir y lo que hay que resolver a mano. */
export function PorSubir({ barberia, slug }: { barberia: string; slug: string }) {
  const suyos = useCola().filter((p) => p.barberia === barberia);
  const [quitando, setQuitando] = useState<Pendiente>();
  if (!suyos.length) return null;
  const rechazados = suyos.filter((p) => p.rechazo);
  const esperan = suyos.length - rechazados.length;
  return (
    <div className="max-w-md space-y-3">
      {esperan > 0 && (
        <p role="status" className="flex items-center gap-2 font-bold text-alerta">
          <CloudUpload aria-hidden size={18} />
          {esperan === 1 ? '1 cambio por subir' : `${esperan} cambios por subir`}
        </p>
      )}
      {rechazados.map((p) => (
        <div key={p.clave} role="alert" className="tarjeta space-y-2 p-4">
          <p className="flex items-center gap-2 font-bold text-peligro">
            <CircleAlert aria-hidden size={18} />
            No se guardó
          </p>
          <p className="break-words">
            <b>
              {`${p.cita.nombre} ${p.cita.apellido}`.trim()}
            </b>
            {`, ${tituloDia(p.cita.fecha, hoyLocal())}, ${hora12(p.cita.hora)}`}
            {p.tipo === 'estado' && ` · ${QUE[p.hacia]}`}
            {p.tipo === 'pago' && ' · Medio de pago'}
          </p>
          <p>{MOTIVOS[p.rechazo!.codigo] ?? 'No se pudo guardar.'}</p>
          {p.tipo === 'crear' && (
            <Link
              to={`/b/${slug}/citas/nueva?pendiente=${p.clave}&fecha=${p.cita.fecha}`}
              className="boton-principal w-full"
            >
              Elegir otra hora
            </Link>
          )}
          <button type="button" className="boton w-full" onClick={() => setQuitando(p)}>
            Descartar
          </button>
        </div>
      ))}
      {quitando && (
        <Confirmar
          titulo="Descartar el cambio"
          detalle={
            quitando.tipo === 'crear'
              ? 'La cita no se guardará, ni lo que marcaste sobre ella.'
              : 'El cambio no se guardará.'
          }
          si="Sí, descartar"
          confirmar={() => {
            descartar(quitando.clave);
            setQuitando(undefined);
          }}
          volver={() => setQuitando(undefined)}
        />
      )}
    </div>
  );
}
