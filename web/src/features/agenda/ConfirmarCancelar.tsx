import type { ErrorApi } from '../../api/cliente';
import type { CitaAgenda } from '../../api/tipos';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { hora12 } from '../horario/horas';

interface Props {
  cita: CitaAgenda;
  enviando: boolean;
  error: ErrorApi | null;
  confirmar: () => void;
  cerrar: () => void;
}

/** Cancelar libera la hora, así que se pregunta antes. */
export function ConfirmarCancelar({ cita, enviando, error, confirmar, cerrar }: Props) {
  return (
    <Hoja titulo={`Cancelar la cita de ${cita.nombre}`} cerrar={cerrar}>
      <h2 className="text-xl">¿Cancelar la cita de {cita.nombre}?</h2>
      <p>La hora de las {hora12(cita.hora)} queda libre para otros clientes.</p>
      <p className="text-suave">
        {cita.celular
          ? 'Después puedes avisarle por WhatsApp.'
          : 'Avísale al dueño para que le escriba al cliente.'}
      </p>
      <Mensaje error={error} />
      <button
        type="button"
        className="boton boton-peligro w-full"
        disabled={enviando}
        onClick={confirmar}
      >
        Sí, cancelar la cita
      </button>
      <button type="button" data-foco className="boton w-full" onClick={cerrar}>
        No, dejarla
      </button>
    </Hoja>
  );
}
