import { CalendarDays, Check, EyeOff, X } from 'lucide-react';
import type { ReactNode } from 'react';
import { Link } from 'react-router';
import type { ErrorApi } from '../../api/cliente';
import type { CitaAgenda, DiaAgenda, EstadoCita, Medio } from '../../api/tipos';
import { CopiarEnlace } from '../../componentes/CopiarEnlace';
import { Estrellas } from '../../componentes/Estrellas';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { esLocal, type CitaVista } from '../../sinConexion/cola';
import { hora12 } from '../horario/horas';
import { BotonesMedio } from '../caja/BotonesMedio';
import { pesos } from '../reserva/textos';
import { ConfirmarCancelar } from './ConfirmarCancelar';
import { InsigniaAsiste, InsigniaCita, InsigniaFaltas, InsigniaPorSubir } from './InsigniaCita';
import { mensaje, mensajeCalificacion } from './mensajes';
import {
  acciones,
  celularLegible,
  otroDia,
  puedeConfirmar,
  serviciosDe,
  tituloDia,
  yaEmpezo,
  type Accion,
} from './textos';

interface Props {
  cita: CitaAgenda;
  dia: DiaAgenda;
  barbero: string;
  moneda: string;
  /** Firma los mensajes al cliente. */
  barberia: string;
  /** La pantalla para moverla; sin permiso no llega. */
  reprogramar?: string;
  /** Lo que se sabe de los gustos del cliente. */
  gustos?: ReactNode;
  /** La foto y «Mi corte» del cliente, si los comparte. */
  corte?: ReactNode;
  /** El avance de fidelidad y su premio. */
  premio?: ReactNode;
  cancelando: boolean;
  enviando: boolean;
  error: ErrorApi | null;
  cambiar: (hacia: EstadoCita) => void;
  /** Anota el medio de pago. */
  pagar: (medio: Medio) => void;
  pedirCancelar: () => void;
  cerrar: () => void;
}

export function HojaCita(props: Props) {
  const { cita, dia, cancelando, enviando, error, cambiar, cerrar } = props;
  const hora = hora12(cita.hora);

  if (cancelando) {
    return (
      <ConfirmarCancelar
        cita={cita}
        enviando={enviando}
        error={error}
        cerrar={cerrar}
        confirmar={() => cambiar('cancelada')}
      />
    );
  }

  const disponibles = acciones(cita, dia);
  const asistencia = disponibles.filter(
    (a) => a.hacia === 'completada' || a.hacia === 'no_asistio',
  );
  // Una cita que el servidor aún no conoce solo admite la asistencia.
  const local = esLocal(cita.id);
  const cancelar = local ? undefined : disponibles.find((a) => a.hacia === 'cancelada');
  const resto = disponibles.filter((a) => !asistencia.includes(a) && a.hacia !== 'cancelada');
  const abierta = cita.estado === 'reservada' || cita.estado === 'confirmada';
  const whatsapp = mensaje(cita, props.barberia, dia);
  // Fuera de los 30 días el enlace ya no deja calificar.
  const porCalificar =
    cita.estado === 'completada' && !cita.estrellas && otroDia(cita.fecha, 30) >= dia.hoy;
  const pedida = porCalificar ? mensajeCalificacion(cita, props.barberia, props.barbero) : null;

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
  const cobra = dia.caja && cita.estado === 'completada' && cita.en_caja && cita.precio > 0;
  const servicios = serviciosDe(cita);
  const datos: [string, ReactNode][] = [
    ['Cuándo', `${tituloDia(cita.fecha, dia.hoy)}, ${hora}`],
    servicios.length === 1
      ? ['Servicio', `${cita.servicio}, ${cita.duracion_min} min`]
      : [
          'Servicios',
          <>
            {servicios.map((s) => (
              <span key={s.id} className="block">
                {s.nombre} · {pesos(s.precio, props.moneda)}
              </span>
            ))}
            <span className="block text-sm font-normal text-suave">
              {cita.duracion_min} min en total
            </span>
          </>,
        ],
    ['Barbero', props.barbero],
    ['Valor', pesos(cita.precio, props.moneda)],
    ...(cita.celular ? ([['Celular', celularLegible(cita.celular)]] as [string, string][]) : []),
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
          <InsigniaAsiste cita={cita} />
          <InsigniaFaltas cita={cita} larga />
          {(cita as CitaVista).por_subir && <InsigniaPorSubir />}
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
      {props.corte}
      <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-1.5">
        {datos.map(([titulo, valor]) => (
          <div key={titulo} className="col-span-2 grid grid-cols-subgrid">
            <dt className="text-suave">{titulo}</dt>
            <dd className="text-right font-bold break-words">{valor}</dd>
          </div>
        ))}
      </dl>
      {props.premio}
      {cobra && (
        <div className="space-y-2">
          <p className="font-bold">¿Cómo pagó?</p>
          <BotonesMedio elegido={cita.medio_pago} ocupado={enviando} elegir={props.pagar} />
        </div>
      )}
      {props.gustos}
      <Mensaje error={error} />
      {cita.estrellas != null && (
        <p className="flex items-center justify-between gap-3">
          <span className="text-suave">Calificación</span>
          <Estrellas valor={cita.estrellas} />
        </p>
      )}
      {pedida && (
        <a
          className="boton-principal w-full"
          href={pedida.enlace}
          target="_blank"
          rel="noopener noreferrer"
        >
          {pedida.etiqueta}
        </a>
      )}
      {porCalificar && !cita.celular && cita.codigo && (
        <CopiarEnlace texto="Copiar enlace para calificar" ruta={`/c#${cita.codigo}`} />
      )}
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
      {abierta && !local && props.reprogramar && (
        <Link to={props.reprogramar} className="boton w-full">
          <CalendarDays aria-hidden size={18} />
          Reprogramar
        </Link>
      )}
      {whatsapp && (
        <a
          className="boton h-auto w-full py-2 text-center whitespace-normal"
          href={whatsapp.enlace}
          target="_blank"
          rel="noopener noreferrer"
        >
          {whatsapp.etiqueta}
        </a>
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
