import {
  CalendarDays,
  Check,
  ChevronRight,
  Clock,
  Contact,
  Scissors,
  SlidersHorizontal,
  Store,
  User,
  Users,
} from 'lucide-react';
import { Link } from 'react-router';
import type { Barbero, PanelBarberia, Permiso, Servicio } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Iniciales } from '../../componentes/Iniciales';
import { Insignia } from '../../componentes/Insignia';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { hoy, turno } from '../horario/horas';
import { EstadoPermiso } from '../permisos/EstadoPermiso';
import { ConBarberia } from './ConBarberia';

export function Panel() {
  return <ConBarberia>{(barberia) => <InicioPanel barberia={barberia} />}</ConBarberia>;
}

export function InicioPanel({ barberia }: { barberia: PanelBarberia }) {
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
      {rol === 'dueno' ? <DelDueno barberia={barberia} /> : <DelBarbero barberia={barberia} />}
    </section>
  );
}

const ICONO = 'shrink-0';

function DelBarbero({ barberia: { id, slug } }: { barberia: PanelBarberia }) {
  const [barberos] = useRecurso<Barbero[]>(`/barberias/${id}/barberos`);
  const mio = barberos.estado === 'listo' ? barberos.datos.find((b) => b.es_mio) : undefined;
  const deHoy = mio?.horario.find((j) => j.dia === hoy());
  const [permisos] = useRecurso<Permiso[]>(`/barberias/${id}/permisos`);
  const esperando =
    permisos.estado === 'listo' && permisos.datos.some((p) => p.es_mio && p.estado === 'pendiente');
  return (
    <>
      <ul className="border-t-2 border-borde">
        <Renglon a={`/b/${slug}/horario`} inicio={<CalendarDays aria-hidden className={ICONO} />}>
          <Titulo>Mi horario</Titulo>
          <span className="text-sm text-suave">
            {mio ? `Hoy: ${deHoy ? turno(deHoy) : 'libre'}` : 'Tus días y horas'}
          </span>
        </Renglon>
        <Renglon a={`/b/${slug}/permisos`} inicio={<Clock aria-hidden className={ICONO} />}>
          <Titulo>Mis permisos</Titulo>
          <span className="block text-sm text-suave">Pedir y ver respuestas</span>
          {esperando && <EstadoPermiso estado="pendiente" />}
        </Renglon>
        <Renglon a={`/b/${slug}/perfil`} inicio={<User aria-hidden className={ICONO} />}>
          <Titulo>Mi perfil</Titulo>
          <span className="text-sm text-suave">Foto, especialidades y redes</span>
        </Renglon>
        <Renglon a={`/b/${slug}/servicios`} inicio={<Scissors aria-hidden className={ICONO} />}>
          <Titulo>Servicios</Titulo>
          <span className="text-sm text-suave">Precios y duración</span>
        </Renglon>
      </ul>
    </>
  );
}

const cuantos = (n: number, uno: string) => `${n} ${uno}${n === 1 ? '' : 's'}`;

function DelDueno({ barberia: { id, slug } }: { barberia: PanelBarberia }) {
  const [servicios, repetirServicios] = useRecurso<Servicio[]>(`/barberias/${id}/servicios`);
  const [barberos, repetirBarberos] = useRecurso<Barbero[]>(`/barberias/${id}/barberos`);
  const [permisos] = useRecurso<Permiso[]>(`/barberias/${id}/permisos`);
  if (servicios.estado === 'error') {
    return <AvisoError codigo={servicios.codigo} reintentar={repetirServicios} />;
  }
  if (barberos.estado === 'error') {
    return <AvisoError codigo={barberos.codigo} reintentar={repetirBarberos} />;
  }
  if (servicios.estado === 'cargando' || barberos.estado === 'cargando') return <Cargando />;

  const conServicio = servicios.datos.filter((s) => s.activo).length;
  const activos = barberos.datos.filter((b) => b.activo);
  const conBarbero = activos.length;
  const faltan = activos.filter((b) => b.horario.length === 0).map((b) => b.nombre);
  const porResponder =
    permisos.estado === 'listo' ? permisos.datos.filter((p) => p.estado === 'pendiente').length : 0;
  const filaPermisos = (
    <Renglon a={`/b/${slug}/permisos`} inicio={<CalendarDays aria-hidden className={ICONO} />}>
      <Titulo>Permisos</Titulo>
      <span className="block text-sm text-suave">Festivos, vacaciones y salidas</span>
      {porResponder > 0 && (
        <span className="inline-flex items-center gap-1 rounded-full border-2 border-current px-2 text-xs font-bold insignia-aviso">
          <Clock aria-hidden size={12} />
          {porResponder} por responder
        </span>
      )}
    </Renglon>
  );
  const filaClientes = (
    <Renglon a={`/b/${slug}/clientes`} inicio={<Contact aria-hidden className={ICONO} />}>
      <Titulo>Clientes</Titulo>
      <span className="text-sm text-suave">Fichas, gustos e historial</span>
    </Renglon>
  );
  const miPagina = (
    <Renglon a={`/b/${slug}/mi-pagina`} inicio={<Store aria-hidden className={ICONO} />}>
      <Titulo>Mi página</Titulo>
      <span className="text-sm text-suave">Logo, portada, datos y colores</span>
    </Renglon>
  );
  const ajustes = (
    <Renglon a={`/b/${slug}/ajustes`} inicio={<SlidersHorizontal aria-hidden className={ICONO} />}>
      <Titulo>Ajustes</Titulo>
      <span className="text-sm text-suave">WhatsApp, intervalo y cancelación</span>
    </Renglon>
  );

  if (conServicio === 0 || conBarbero === 0 || faltan.length > 0) {
    const soloHorarios = conServicio > 0 && conBarbero > 0;
    return (
      <>
        <div>
          <h2 className="text-xl">
            {soloHorarios
              ? 'Falta un paso'
              : conServicio
                ? 'Vas bien. Sigue el equipo.'
                : 'Deja tu barbería lista'}
          </h2>
          <p className="text-suave">
            {soloHorarios
              ? 'Con los horarios, tus clientes ya podrán reservar.'
              : 'Con esto tus clientes podrán reservar.'}
          </p>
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
          <Paso
            numero={3}
            a={conBarbero ? `/b/${slug}/barberos` : undefined}
            hecho={conBarbero > 0 && faltan.length === 0}
            titulo="Pon los horarios"
            detalle={detalleHorarios(conBarbero, faltan)}
          />
        </ol>
        <ul>
          {filaClientes}
          {filaPermisos}
          {miPagina}
          {ajustes}
        </ul>
      </>
    );
  }
  return (
    <>
      <ul className="border-t-2 border-borde">
        {filaClientes}
        {filaPermisos}
        <Renglon a={`/b/${slug}/servicios`} inicio={<Scissors aria-hidden className={ICONO} />}>
          <Titulo>Servicios</Titulo>
          <span className="text-sm text-suave">{cuantos(conServicio, 'activo')}</span>
        </Renglon>
        <Renglon a={`/b/${slug}/barberos`} inicio={<Users aria-hidden className={ICONO} />}>
          <Titulo>Barberos</Titulo>
          <span className="text-sm text-suave">{cuantos(conBarbero, 'activo')}</span>
        </Renglon>
        {miPagina}
        {ajustes}
      </ul>
    </>
  );
}

function detalleHorarios(barberos: number, faltan: string[]) {
  if (!barberos) return 'Cuando tengas barberos';
  if (!faltan.length) return 'Hecho';
  const lista = new Intl.ListFormat('es').format(faltan);
  return `${faltan.length === 1 ? 'Falta' : 'Faltan'} ${lista}`;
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
