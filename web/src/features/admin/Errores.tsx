import type { ErrorNavegador } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { hora12 } from '../horario/horas';
import { corta } from './formato';

/** «2027-01-01 15:30», ya en hora de Colombia. */
const cuando = (momento: string) =>
  `${corta(momento.slice(0, 10))}, ${hora12(momento.slice(11))}`;

/** Los fallos de los navegadores (spec 28). */
export function Errores() {
  const [lista, reintentar, recargar] = useRecurso<ErrorNavegador[]>('/admin/errores');
  const { enviar, enviando, error } = useEnvio();

  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }

  async function resolver(id: string) {
    const quedo = await enviar(`/admin/errores/${id}`, { metodo: 'DELETE' });
    if (quedo !== null) recargar();
  }

  return (
    <section className="space-y-4">
      <Volver a="/admin">Barberías</Volver>
      <h1 className="text-3xl">Errores</h1>
      {lista.datos.length === 0 && <p className="text-suave">No hay errores.</p>}
      <Mensaje error={error} />
      <ul className="space-y-3">
        {lista.datos.map((e) => (
          <li key={e.id} className="tarjeta space-y-2 px-4 py-3">
            <p className="font-bold break-words">{e.mensaje}</p>
            <p className="text-sm break-words text-suave">
              {`${e.pantalla} · ${e.version} · ${e.equipo}`}
            </p>
            <p className="text-sm">
              {e.veces === 1
                ? `1 vez, ${cuando(e.ultima)}`
                : `${e.veces} veces, de ${cuando(e.primera)} a ${cuando(e.ultima)}`}
            </p>
            {e.traza && (
              <details>
                <summary className="flex min-h-11 cursor-pointer items-center font-bold text-acento">
                  Ver traza
                </summary>
                <pre className="max-h-64 overflow-auto text-xs whitespace-pre-wrap [overflow-wrap:anywhere]">
                  {e.traza}
                </pre>
              </details>
            )}
            <button
              type="button"
              className="boton w-full"
              disabled={enviando}
              onClick={() => void resolver(e.id)}
            >
              Resuelto
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
