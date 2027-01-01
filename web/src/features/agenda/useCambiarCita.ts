import { useRef } from 'react';
import { claveNueva } from '../../api/clave';
import type { ErrorApi } from '../../api/cliente';
import type { CitaAgenda, EstadoCita } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { CITAS_CAMBIARON } from '../../componentes/MenuPanel';
import { encolar, esLocal, leerCola, puedeSinConexion, type CitaVista } from '../../sinConexion/cola';

const AVISOS: Record<EstadoCita, string> = {
  reservada: '',
  confirmada: 'Cita confirmada',
  completada: 'Marcada como atendida',
  no_asistio: 'Marcada como inasistencia',
  cancelada: 'Cita cancelada',
};

const AVISO_GUARDADO = 'Guardado en el celular. Falta subirlo.';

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
    const sePuede = puedeSinConexion(cita.estado, hacia);
    const aLaCola = () => {
      // Se guarda como se veía, sin la marca de pantalla.
      const vista: CitaVista = { ...cita };
      delete vista.por_subir;
      encolar({ tipo: 'estado', clave, barberia, cita: vista, hacia, tocado: Date.now() });
      claves.current.delete(orden);
      return AVISO_GUARDADO;
    };
    // Si ya hay algo suyo por subir, este va detrás para no adelantarse.
    const detras =
      esLocal(cita.id) ||
      leerCola().some((p) => !p.rechazo && p.barberia === barberia && p.cita.id === cita.id);
    if (sePuede && detras) return aLaCola();

    let motivo: ErrorApi | undefined;
    const quedo = await enviar<CitaAgenda>(
      `/barberias/${barberia}/citas/${cita.id}/estado`,
      {
        metodo: 'POST',
        cuerpo: { estado: hacia, estado_visto: cita.estado },
        cabeceras: { 'Idempotency-Key': clave },
        espera: 15000,
      },
      (fallo) => {
        motivo = fallo;
        alFallar?.(fallo);
      },
    );
    if (!quedo) {
      if (!sePuede || motivo?.codigo !== 'sin_conexion') return null;
      olvidar();
      return aLaCola();
    }
    claves.current.delete(orden);
    window.dispatchEvent(new Event(CITAS_CAMBIARON));
    return AVISOS[hacia];
  }

  return { cambiar, enviando, error, olvidar };
}
