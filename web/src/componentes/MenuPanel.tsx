import { CalendarDays, Clock, LayoutGrid } from 'lucide-react';
import { useEffect } from 'react';
import { Link, useLocation } from 'react-router';
import type { CitaAgenda, PanelBarberia } from '../api/tipos';
import { useRecurso } from '../api/useRecurso';

/** Lo dispara quien cambia una cita, para que la cuenta de solicitudes se ponga al día. */
export const CITAS_CAMBIARON = 'parce:citas';

/** El menú de abajo del panel. */
export function MenuPanel({ barberia: { id, slug, rol } }: { barberia: PanelBarberia }) {
  const { pathname } = useLocation();
  const [solicitudes, , recargar] = useRecurso<CitaAgenda[]>(`/barberias/${id}/solicitudes`);
  useEffect(() => {
    window.addEventListener(CITAS_CAMBIARON, recargar);
    return () => window.removeEventListener(CITAS_CAMBIARON, recargar);
  }, [recargar]);

  // Al barbero sin permiso el servidor le niega las solicitudes: no se le ofrecen.
  const conSolicitudes = rol === 'dueno' || solicitudes.estado === 'listo';
  const pendientes = solicitudes.estado === 'listo' ? solicitudes.datos.length : 0;
  const aqui = pathname.endsWith('/panel')
    ? 'panel'
    : pathname.endsWith('/solicitudes')
      ? 'solicitudes'
      : 'mas';
  const enlaces = [
    { a: 'panel', texto: 'Agenda', Icono: CalendarDays, cuenta: 0 },
    ...(conSolicitudes
      ? [{ a: 'solicitudes', texto: 'Solicitudes', Icono: Clock, cuenta: pendientes }]
      : []),
    { a: 'mas', texto: 'Más', Icono: LayoutGrid, cuenta: 0 },
  ];

  return (
    <nav
      aria-label="Panel"
      data-menu
      className="fixed inset-x-0 bottom-0 z-10 border-t border-borde bg-superficie pb-[env(safe-area-inset-bottom)]"
    >
      <ul className="mx-auto flex max-w-md">
        {enlaces.map(({ a, texto, Icono, cuenta }) => (
          <li key={a} className="min-w-0 flex-1">
            <Link
              to={`/b/${slug}/${a}`}
              aria-current={aqui === a ? 'page' : undefined}
              className="-mt-px flex min-h-16 flex-col items-center justify-center gap-1 border-t-3 border-transparent text-sm font-bold text-suave aria-[current=page]:border-relleno aria-[current=page]:text-texto"
            >
              <span className="relative">
                <Icono aria-hidden size={24} />
                {cuenta > 0 && (
                  <span className="absolute -top-2 left-3.5 min-w-5 rounded-full bg-peligro px-1 text-center text-xs leading-5 text-fondo">
                    {cuenta}
                  </span>
                )}
              </span>
              {texto}
            </Link>
          </li>
        ))}
      </ul>
    </nav>
  );
}
