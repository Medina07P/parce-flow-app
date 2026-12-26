import { Check, ChevronRight, Scissors, SlidersHorizontal, User, Users } from 'lucide-react';
import { Link } from 'react-router';
import type { Barbero, PanelBarberia, Servicio } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Iniciales } from '../../componentes/Iniciales';
import { Insignia } from '../../componentes/Insignia';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { ConBarberia } from './ConBarberia';

export function Panel() {
  return <ConBarberia>{(barberia) => <Inicio barberia={barberia} />}</ConBarberia>;
}

function Inicio({ barberia }: { barberia: PanelBarberia }) {
  const { nombre, rol, estado } = barberia;
  return (
    <section className="space-y-4">
      <div className="flex items-center gap-4 rounded-2xl border-2 border-texto bg-superficie p-4">
        <Iniciales nombre={nombre} />
        <div>
          <h1 className="text-2xl">{nombre}</h1>
          <p className="text-suave">{rol === 'dueno' ? 'Dueño' : 'Barbero'}</p>
        </div>
      </div>
      <Insignia estado={estado} />
      {rol === 'dueno' ? <DelDueno barberia={barberia} /> : <DelBarbero slug={barberia.slug} />}
    </section>
  );
}

const ICONO = 'shrink-0';

function DelBarbero({ slug }: { slug: string }) {
  return (
    <>
      <ul className="border-t-2 border-borde">
        <Renglon a={`/b/${slug}/perfil`} inicio={<User aria-hidden className={ICONO} />}>
          <Titulo>Mi perfil</Titulo>
          <span className="text-sm text-suave">Foto y descripción</span>
        </Renglon>
        <Renglon a={`/b/${slug}/servicios`} inicio={<Scissors aria-hidden className={ICONO} />}>
          <Titulo>Servicios</Titulo>
          <span className="text-sm text-suave">Precios y duración</span>
        </Renglon>
      </ul>
      <p className="text-sm text-suave">Tu horario y tus permisos llegan en la siguiente entrega.</p>
    </>
  );
}

const cuantos = (n: number, uno: string) => `${n} ${uno}${n === 1 ? '' : 's'}`;

function DelDueno({ barberia: { id, slug } }: { barberia: PanelBarberia }) {
  const [servicios, repetirServicios] = useRecurso<Servicio[]>(`/barberias/${id}/servicios`);
  const [barberos, repetirBarberos] = useRecurso<Barbero[]>(`/barberias/${id}/barberos`);
  if (servicios.estado === 'error') {
    return <AvisoError codigo={servicios.codigo} reintentar={repetirServicios} />;
  }
  if (barberos.estado === 'error') {
    return <AvisoError codigo={barberos.codigo} reintentar={repetirBarberos} />;
  }
  if (servicios.estado === 'cargando' || barberos.estado === 'cargando') return <Cargando />;

  const conServicio = servicios.datos.filter((s) => s.activo).length;
  const conBarbero = barberos.datos.filter((b) => b.activo).length;
  const ajustes = (
    <Renglon a={`/b/${slug}/ajustes`} inicio={<SlidersHorizontal aria-hidden className={ICONO} />}>
      <Titulo>Ajustes</Titulo>
      <span className="text-sm text-suave">WhatsApp, intervalo y cancelación</span>
    </Renglon>
  );

  if (conServicio === 0 || conBarbero === 0) {
    return (
      <>
        <div>
          <h2 className="text-xl">
            {conServicio ? 'Vas bien. Sigue el equipo.' : 'Deja tu barbería lista'}
          </h2>
          <p className="text-suave">Con esto tus clientes podrán reservar.</p>
        </div>
        <ol className="border-t-2 border-borde">
          <Paso
            numero={1}
            a={`/b/${slug}/servicios`}
            hecho={conServicio > 0}
            titulo={conServicio ? 'Servicios' : 'Agrega tus servicios'}
            detalle={
              conServicio
                ? `Hecho: ${cuantos(conServicio, 'servicio')}`
                : 'Qué haces, cuánto dura y cuánto vale'
            }
          />
          <Paso
            numero={2}
            a={`/b/${slug}/barberos`}
            hecho={conBarbero > 0}
            titulo={conBarbero ? 'Barberos' : 'Agrega tus barberos'}
            detalle={
              conBarbero ? `Hecho: ${cuantos(conBarbero, 'barbero')}` : 'Incluido tú, si cortas'
            }
          />
          <Paso numero={3} titulo="Pon los horarios" detalle="Llega en la siguiente entrega" />
        </ol>
        <ul>{ajustes}</ul>
      </>
    );
  }
  return (
    <>
      <ul className="border-t-2 border-borde">
        <Renglon a={`/b/${slug}/servicios`} inicio={<Scissors aria-hidden className={ICONO} />}>
          <Titulo>Servicios</Titulo>
          <span className="text-sm text-suave">{cuantos(conServicio, 'activo')}</span>
        </Renglon>
        <Renglon a={`/b/${slug}/barberos`} inicio={<Users aria-hidden className={ICONO} />}>
          <Titulo>Barberos</Titulo>
          <span className="text-sm text-suave">{cuantos(conBarbero, 'activo')}</span>
        </Renglon>
        {ajustes}
      </ul>
      <p className="text-sm text-suave">La agenda llega en una entrega posterior.</p>
    </>
  );
}

/** El primer uso es una secuencia, por eso se numera. Sin `a`, todavía no se puede hacer. */
function Paso({
  numero,
  titulo,
  detalle,
  hecho = false,
  a,
}: {
  numero: number;
  titulo: string;
  detalle: string;
  hecho?: boolean;
  a?: string;
}) {
  const marco = hecho
    ? 'border-bien text-bien'
    : a
      ? 'border-texto'
      : 'border-dashed border-borde text-suave';
  const contenido = (
    <>
      <span
        aria-hidden="true"
        className={`font-titulo grid size-10 shrink-0 place-items-center rounded-xl border-2 text-lg font-extrabold ${marco}`}
      >
        {hecho ? <Check size={22} /> : numero}
      </span>
      <span className="min-w-0 flex-1">
        <Titulo>{titulo}</Titulo>
        <span className="text-sm text-suave">{detalle}</span>
      </span>
      {a && <ChevronRight aria-hidden className="shrink-0" />}
    </>
  );
  const clase = 'flex min-h-18 items-center gap-3 py-2';
  return (
    <li className="border-b-2 border-borde">
      {a ? (
        <Link to={a} className={clase}>
          {contenido}
        </Link>
      ) : (
        <div className={clase}>{contenido}</div>
      )}
    </li>
  );
}
