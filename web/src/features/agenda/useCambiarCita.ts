import { useRef } from 'react';
import { claveNueva } from '../../api/clave';
import type { ErrorApi } from '../../api/cliente';
import type { CitaAgenda, EstadoCita } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { CITAS_CAMBIARON } from '../../componentes/MenuPanel';

const AVISOS: Record<EstadoCita, string> = {
  reservada: '',
  confirmada: 'Cita confirmada',
  completada: 'Marcada como atendida',
  no_asistio: 'Marcada como inasistencia',
  cancelada: 'Cita cancelada',
};

/** Cambia el estado de una cita. Repetir el mismo toque sin respuesta usa la misma clave. */
export function useCambiarCita(barberia: string) {
  const { enviar, enviando, error, olvidar } = useEnvio();
  const claves = useRef(new Map<string, string>());

  async function cambiar(
    cita: CitaAgenda,
    hacia: EstadoCita,
    alFallar?: (error: ErrorApi) => void,
  ): Promise<string | null> {
    const orden = `${cita.id}:${cita.estado}:${hacia}`;
    const clave = claves.current.get(orden) ?? claveNueva();
    claves.current.set(orden, clave);
    const quedo = await enviar<CitaAgenda>(
      `/barberias/${barberia}/citas/${cita.id}/estado`,
      {
        metodo: 'POST',
        cuerpo: { estado: hacia, estado_visto: cita.estado },
        cabeceras: { 'Idempotency-Key': clave },
      },
      alFallar,
    );
    if (!quedo) return null;
    claves.current.delete(orden);
    window.dispatchEvent(new Event(CITAS_CAMBIARON));
    return AVISOS[hacia];
  }

  return { cambiar, enviando, error, olvidar };
}
