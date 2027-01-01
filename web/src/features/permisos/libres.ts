import type { Barbero, CitaAgenda, DiaAgenda } from '../../api/tipos';
import { problema } from '../agenda/agendar';
import { minutos, serviciosDe } from '../agenda/textos';

/** Lo que queda a la vista de una cita ya resuelta; `cita` es como quedó. */
export interface Resuelta {
  cita: CitaAgenda;
  que: string;
}

/** Quienes hacen el servicio y están libres y en horario a esa hora. */
export function libres(cita: CitaAgenda, barberos: Barbero[], dia: DiaAgenda): Barbero[] {
  return barberos.filter((b) => {
    const hace = serviciosDe(cita).every((s) => b.servicios.includes(s.id));
    if (b.id === cita.barbero_id || !b.activo || !hace) {
      return false;
    }
    const columna = dia.barberos.find((c) => c.id === b.id);
    return (
      !!columna && !problema(columna, dia.citas, minutos(cita.hora), cita.duracion_min, cita.id)
    );
  });
}
