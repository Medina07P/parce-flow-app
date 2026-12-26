import type { Barbero, Servicio } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';

/** Barberos y servicios juntos: las fichas necesitan ambos. */
export function useEquipo(barberia: string) {
  const [barberos, repetirBarberos] = useRecurso<Barbero[]>(`/barberias/${barberia}/barberos`);
  const [servicios, repetirServicios] = useRecurso<Servicio[]>(`/barberias/${barberia}/servicios`);
  const reintentar = () => {
    repetirBarberos();
    repetirServicios();
  };
  if (barberos.estado === 'error') return { error: barberos.codigo, reintentar };
  if (servicios.estado === 'error') return { error: servicios.codigo, reintentar };
  if (barberos.estado === 'cargando' || servicios.estado === 'cargando') return { reintentar };
  return { datos: { barberos: barberos.datos, servicios: servicios.datos }, reintentar };
}
