import type { Barbero, Permiso } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';

/** Permisos y barberos juntos: las pantallas necesitan ambos. */
export function usePermisos(barberia: string) {
  const [permisos, repetirPermisos] = useRecurso<Permiso[]>(`/barberias/${barberia}/permisos`);
  const [barberos, repetirBarberos] = useRecurso<Barbero[]>(`/barberias/${barberia}/barberos`);
  const reintentar = () => {
    repetirPermisos();
    repetirBarberos();
  };
  if (permisos.estado === 'error') return { error: permisos.codigo, reintentar };
  if (barberos.estado === 'error') return { error: barberos.codigo, reintentar };
  if (permisos.estado === 'cargando' || barberos.estado === 'cargando') return { reintentar };
  return { datos: { permisos: permisos.datos, barberos: barberos.datos }, reintentar };
}
