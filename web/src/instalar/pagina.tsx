import { Navigate } from 'react-router';
import { useManifiesto } from '../features/mi/useManifiesto';
import { esIPhone, INICIO, vuelveA } from './instalacion';

/**
 * Para que el icono abra la barbería o la cita desde donde se instaló. Chrome no deja instalar sin
 * `start_url`; iPhone, sin él, abre la página donde se agregó.
 */
export function useManifiestoDePagina() {
  useManifiesto(esIPhone() ? '/manifest-cita.webmanifest' : '/manifest-pagina.webmanifest');
}

/** `/abrir`: el inicio de ese manifiesto. */
export function Abrir() {
  const guardado = localStorage.getItem(INICIO) ?? '';
  return <Navigate to={vuelveA(guardado) ? guardado : '/'} replace />;
}
