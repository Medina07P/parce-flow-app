import { EyeOff } from 'lucide-react';
import { useState } from 'react';
import { ErrorApi, pedir } from '../../api/cliente';
import type { Barbero, CalificacionesDelEquipo, PanelBarberia } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Estrellas } from '../../componentes/Estrellas';
import { Mensaje } from '../../componentes/Mensaje';
import { cuantas, nota } from '../../componentes/nota';
import { Volver } from '../../componentes/Volver';
import { useSesion } from '../../sesion/contexto';
import { ConBarberia } from '../panel/ConBarberia';
import { diaLargo } from '../clientes/textos';

export function Calificaciones() {
  return <ConBarberia>{(barberia) => <Vista barberia={barberia} />}</ConBarberia>;
}

function Vista({ barberia }: { barberia: PanelBarberia }) {
  const dueno = barberia.rol === 'dueno';
  // Cada página es su propio pedido; «Ver más» agrega una.
  const [{ barbero, paginas }, setPedido] = useState({ barbero: '', paginas: 1 });
  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      <h1 className="text-2xl">{dueno ? 'Calificaciones' : 'Mis calificaciones'}</h1>
      {dueno && (
        <>
          <Filtro
            barberia={barberia.id}
            elegido={barbero}
            elegir={(barbero) => setPedido({ barbero, paginas: 1 })}
          />
          <p className="text-sm text-suave">
            Ocultar quita el comentario de la página. Las estrellas siguen contando.
          </p>
        </>
      )}
      {Array.from({ length: paginas }, (_, i) => (
        <Pagina
          key={`${barbero}:${i}`}
          barberia={barberia}
          barbero={barbero}
          pagina={i}
          mas={i === paginas - 1 ? () => setPedido({ barbero, paginas: i + 2 }) : undefined}
        />
      ))}
    </section>
  );
}

function Filtro({
  barberia,
  elegido,
  elegir,
}: {
  barberia: string;
  elegido: string;
  elegir: (id: string) => void;
}) {
  const [barberos] = useRecurso<Barbero[]>(`/barberias/${barberia}/barberos`);
  if (barberos.estado !== 'listo' || barberos.datos.length < 2) return null;
  return (
    <div role="group" aria-label="Barbero" className="-mx-4 flex gap-2 overflow-x-auto px-4 py-1">
      {[{ id: '', nombre: 'Todos' }, ...barberos.datos].map((b) => (
        <button
          key={b.id}
          type="button"
          aria-pressed={b.id === elegido}
          onClick={() => elegir(b.id)}
          className="min-h-11 shrink-0 cursor-pointer rounded-full border-2 border-borde bg-superficie px-4 aria-pressed:border-texto aria-pressed:font-bold"
        >
          {b.nombre}
        </button>
      ))}
    </div>
  );
}

interface PropsPagina {
  barberia: PanelBarberia;
  barbero: string;
  pagina: number;
  /** Solo la última ofrece traer otra. */
  mas?: () => void;
}

function Pagina({ barberia, barbero, pagina, mas }: PropsPagina) {
  const filtro = barbero ? `barbero=${barbero}&` : '';
  const [lista, reintentar, recargar] = useRecurso<CalificacionesDelEquipo>(
    `/barberias/${barberia.id}/calificaciones?${filtro}pagina=${pagina}`,
  );
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  if (lista.estado === 'cargando') return <Cargando />;
  const { promedio, total, hay_mas, lista: filas } = lista.datos;
  return (
    <>
      {pagina === 0 &&
        (promedio == null ? (
          <div className="tarjeta space-y-1 p-4">
            <p className="font-bold">Sin calificaciones todavía.</p>
            <p className="text-suave">Pídelas desde una cita atendida en la agenda.</p>
          </div>
        ) : (
          <p className="flex items-center gap-3">
            <b className="font-titulo text-4xl">{nota(promedio)}</b>
            <span className="grid text-sm text-suave">
              <Estrellas valor={promedio} />
              {cuantas(total)}
            </span>
          </p>
        ))}
      <ul className="space-y-2">
        {filas.map((c) => (
          <Fila key={c.cita_id} barberia={barberia} calificacion={c} cambio={recargar} />
        ))}
      </ul>
      {hay_mas && mas && (
        <button type="button" className="boton w-full" onClick={mas}>
          Ver más
        </button>
      )}
    </>
  );
}

function Fila({
  barberia,
  calificacion: c,
  cambio,
}: {
  barberia: PanelBarberia;
  calificacion: CalificacionesDelEquipo['lista'][number];
  cambio: () => void;
}) {
  const { auth } = useSesion();
  const [enviando, setEnviando] = useState(false);
  const [error, setError] = useState<ErrorApi | null>(null);
  const dueno = barberia.rol === 'dueno';
  const de = [c.nombre, dueno && `con ${c.barbero}`, diaLargo(c.fecha)].filter(Boolean);

  async function cambiar() {
    setEnviando(true);
    setError(null);
    try {
      await pedir(`/barberias/${barberia.id}/calificaciones/${c.cita_id}`, await auth.token(), {
        metodo: 'PATCH',
        cuerpo: { oculta: !c.oculta },
      });
      cambio();
    } catch (fallo) {
      setError(fallo instanceof ErrorApi ? fallo : new ErrorApi('sin_conexion'));
    } finally {
      setEnviando(false);
    }
  }

  return (
    <li className="tarjeta space-y-2 p-4">
      <p className="flex flex-wrap items-center justify-between gap-2">
        <Estrellas valor={c.estrellas} tamano={16} />
        <span className="text-sm text-suave">{de.join(' · ')}</span>
      </p>
      {c.comentario && <p className="break-words whitespace-pre-line">{c.comentario}</p>}
      {c.oculta && (
        <p className="inline-flex items-center gap-1 rounded-full border-2 border-current px-2 text-sm font-bold text-suave">
          <EyeOff aria-hidden size={14} />
          Oculto al público
        </p>
      )}
      {dueno && c.comentario && (
        <button
          type="button"
          className="boton w-full"
          disabled={enviando}
          onClick={() => void cambiar()}
        >
          {c.oculta ? 'Mostrar comentario' : 'Ocultar comentario'}
        </button>
      )}
      <Mensaje error={error} />
    </li>
  );
}
