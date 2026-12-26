import { Check, EyeOff, X } from 'lucide-react';
import type { ErrorApi } from '../../api/cliente';
import type { CitaAgenda, DiaAgenda, EstadoCita } from '../../api/tipos';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { hora12 } from '../horario/horas';
import { pesos } from '../reserva/textos';
import { InsigniaCita } from './InsigniaCita';
import { acciones, puedeConfirmar, tituloDia, yaEmpezo, type Accion } from './textos';

interface Props {
  cita: CitaAgenda;
  dia: DiaAgenda;
  barbero: string;
  moneda: string;
  cancelando: boolean;
  enviando: boolean;
  error: ErrorApi | null;
  cambiar: (hacia: EstadoCita) => void;
  pedirCancelar: () => void;
  cerrar: () => void;
}

/** El celular llega como «573001234567»; se lee mejor sin el indicativo. */
const celular = (numero: string) =>
  numero.length === 12 && numero.startsWith('57')
    ? `${numero.slice(2, 5)} ${numero.slice(5, 8)} ${numero.slice(8)}`
    : `+${numero}`;

export function HojaCita(props: Props) {
  const { cita, dia, cancelando, enviando, error, cambiar, cerrar } = props;
  const hora = hora12(cita.hora);

  if (cancelando) {
    return (
      <Hoja key="cancelar" titulo={`Cancelar la cita de ${cita.nombre}`} cerrar={cerrar}>
        <h2 className="text-xl">¿Cancelar la cita de {cita.nombre}?</h2>
        <p>La hora de las {hora} queda libre para otros clientes.</p>
        {!cita.celular && (
          <p className="text-suave">Avísale al dueño para que le escriba al cliente.</p>
        )}
        <Mensaje error={error} />
        <button
          type="button"
          className="boton boton-peligro w-full"
          disabled={enviando}
          onClick={() => cambiar('cancelada')}
        >
          Sí, cancelar la cita
        </button>
        <button type="button" data-foco className="boton w-full" onClick={cerrar}>
          No, dejarla
        </button>
      </Hoja>
    );
  }

  const disponibles = acciones(cita, dia);
  const asistencia = disponibles.filter(
    (a) => a.hacia === 'completada' || a.hacia === 'no_asistio',
  );
  const cancelar = disponibles.find((a) => a.hacia === 'cancelada');
  const resto = disponibles.filter((a) => !asistencia.includes(a) && a !== cancelar);
  const abierta = cita.estado === 'reservada' || cita.estado === 'confirmada';

  const boton = ({ hacia, texto }: Accion, principal: boolean, Icono?: typeof Check) => (
    <button
      key={hacia}
      type="button"
      className={`${principal ? 'boton-principal' : 'boton'} w-full`}
      disabled={enviando}
      onClick={() => cambiar(hacia)}
    >
      {Icono && <Icono aria-hidden size={18} />}
      {texto}
    </button>
  );
  const datos: [string, string][] = [
    ['Cuándo', `${tituloDia(cita.fecha, dia.hoy)}, ${hora}`],
    ['Servicio', `${cita.servicio}, ${cita.duracion_min} min`],
    ['Barbero', props.barbero],
    ['Valor', pesos(cita.precio, props.moneda)],
    ...(cita.celular ? ([['Celular', celular(cita.celular)]] as [string, string][]) : []),
    ...(cita.nota ? ([['Nota', cita.nota]] as [string, string][]) : []),
  ];

  return (
    <Hoja key="detalle" titulo={`Cita de ${cita.nombre} ${cita.apellido}`} cerrar={cerrar}>
      <div className="flex items-start justify-between gap-3">
        <div className="flex min-w-0 flex-col gap-1">
          <h2 className="text-xl">
            {cita.nombre} {cita.apellido}
          </h2>
          <InsigniaCita estado={cita.estado} />
        </div>
        <button
          type="button"
          data-foco
          aria-label="Cerrar"
          className="boton size-11 min-h-11 shrink-0 px-0"
          onClick={cerrar}
        >
          <X aria-hidden size={20} />
        </button>
      </div>
      <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1.5">
        {datos.map(([titulo, valor]) => (
          <div key={titulo} className="col-span-2 grid grid-cols-subgrid">
            <dt className="text-suave">{titulo}</dt>
            <dd className="text-right font-bold break-words">{valor}</dd>
          </div>
        ))}
      </dl>
      <Mensaje error={error} />
      {resto.map((a) =>
        boton(a, a.texto === 'Confirmar', a.texto === 'Confirmar' ? Check : undefined),
      )}
      {asistencia.length > 0 && (
        <div className="grid grid-cols-[repeat(auto-fit,minmax(9rem,1fr))] gap-2">
          {boton(asistencia[0], cita.estado === 'confirmada', Check)}
          {boton(asistencia[1], false, EyeOff)}
        </div>
      )}
      {abierta && !yaEmpezo(cita, dia) && (
        <p className="text-sm text-suave">
          La asistencia se marca desde las {hora}
          {cita.fecha !== dia.hoy && ' de ese día'}
        </p>
      )}
      {cancelar && puedeConfirmar(dia) && (
        <button
          type="button"
          className="boton boton-peligro w-full"
          disabled={enviando}
          onClick={props.pedirCancelar}
        >
          {cancelar.texto}
        </button>
      )}
    </Hoja>
  );
}
