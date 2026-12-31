import { useState } from 'react';
import type { Opiniones as Respuesta } from '../../api/tipos';
import { Estrellas } from '../../componentes/Estrellas';
import { cuantas, nota } from '../../componentes/nota';
import { usePublico } from '../reserva/usePublico';

/** «diciembre», con el año si no es el de hoy. */
function mesDe(mes: string, hoy: string) {
  const otroAno = mes.slice(0, 4) !== hoy.slice(0, 4);
  return new Intl.DateTimeFormat('es-CO', {
    month: 'long',
    year: otroAno ? 'numeric' : undefined,
    timeZone: 'UTC',
  }).format(new Date(`${mes}-01T00:00:00Z`));
}

/** Lo que dicen de un barbero. Si no llega, la página se ve sin ello. */
export function Opiniones({ ruta, hoy }: { ruta: string; hoy: string }) {
  const [primera] = usePublico<Respuesta>(ruta);
  const [paginas, setPaginas] = useState(1);
  if (primera.estado !== 'listo') return null;
  const { promedio, total } = primera.datos;
  const ver = () => setPaginas((n) => n + 1);
  return (
    <section aria-labelledby="calificaciones" className="space-y-3">
      <h2 id="calificaciones" className="text-xl">
        Calificaciones
      </h2>
      {promedio == null ? (
        <p className="text-suave">Sin calificaciones todavía.</p>
      ) : (
        <>
          <p className="flex items-center gap-3">
            <b className="font-titulo text-4xl">{nota(promedio)}</b>
            <span className="grid text-sm text-suave">
              <Estrellas valor={promedio} />
              {cuantas(total)}
            </span>
          </p>
          <ul className="space-y-3">
            <Lista datos={primera.datos} hoy={hoy} ver={paginas === 1 ? ver : null} />
            {Array.from({ length: paginas - 1 }, (_, i) => (
              <Pagina
                key={i}
                ruta={`${ruta}?pagina=${i + 1}`}
                hoy={hoy}
                ver={paginas === i + 2 ? ver : null}
              />
            ))}
          </ul>
        </>
      )}
    </section>
  );
}

function Pagina({ ruta, hoy, ver }: { ruta: string; hoy: string; ver: (() => void) | null }) {
  const [pagina] = usePublico<Respuesta>(ruta);
  return pagina.estado === 'listo' ? <Lista datos={pagina.datos} hoy={hoy} ver={ver} /> : null;
}

function Lista({ datos, hoy, ver }: { datos: Respuesta; hoy: string; ver: (() => void) | null }) {
  return (
    <>
      {datos.lista.map((o, i) => (
        <li key={i} className="space-y-1 border-t-2 border-borde pt-3">
          <p className="flex flex-wrap items-center justify-between gap-2">
            <Estrellas valor={o.estrellas} tamano={16} />
            <span className="text-sm text-suave">
              {[o.nombre, mesDe(o.mes, hoy)].filter(Boolean).join(' · ')}
            </span>
          </p>
          {o.comentario && <p className="break-words whitespace-pre-line">{o.comentario}</p>}
        </li>
      ))}
      {ver && datos.hay_mas && (
        <li>
          <button type="button" className="boton w-full" onClick={ver}>
            Ver más
          </button>
        </li>
      )}
    </>
  );
}
