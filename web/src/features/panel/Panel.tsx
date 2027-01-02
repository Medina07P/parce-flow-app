import {
  CalendarDays,
  ChartColumn,
  CircleHelp,
  Clock,
  Contact,
  Gift,
  Scissors,
  Send,
  SlidersHorizontal,
  Star,
  Store,
  User,
  Users,
  Wallet,
} from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type {
  Barbero,
  CitaAgenda,
  DiaAgenda,
  ListaClientes,
  PanelBarberia,
  Permiso,
  PortadaPublica,
  Servicio,
} from '../../api/tipos';
import { type Recurso, useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Iniciales } from '../../componentes/Iniciales';
import { Insignia } from '../../componentes/Insignia';
import { BotonInstalar } from '../../instalar/BotonInstalar';
import { hoy, turno } from '../horario/horas';
import { Marca } from '../pagina/Marca';
import { PortadaConLogo } from '../pagina/PortadaConLogo';
import { EstadoPermiso } from '../permisos/EstadoPermiso';
import { diaCorto } from '../reserva/textos';
import { usePublico } from '../reserva/usePublico';
import { AvisosDelEquipo } from './AvisosDelEquipo';
import { ConBarberia } from './ConBarberia';
import { Baldosa, Mosaico } from './Mosaico';
import { cuantos, Pasos } from './Pasos';
import { Prueba } from './Prueba';
import { Sugeridos } from './Sugeridos';
import { disponibles, estadoDelDia, proximaAusencia } from './resumen';
import { TarjetaHoy } from './TarjetaHoy';

export function Panel() {
  return <ConBarberia>{(barberia) => <InicioPanel barberia={barberia} />}</ConBarberia>;
}

export function InicioPanel({ barberia }: { barberia: PanelBarberia }) {
  return barberia.rol === 'dueno' ? (
    <DelDueno barberia={barberia} />
  ) : (
    <DelBarbero barberia={barberia} />
  );
}

function Cabecera({
  barberia: { slug, nombre, estado },
  dia,
}: {
  barberia: PanelBarberia;
  dia?: string;
}) {
  // El logo y la portada son públicos; si no llegan, quedan las iniciales.
  const [pagina] = usePublico<PortadaPublica>(`/publico/barberias/${encodeURIComponent(slug)}`);
  const { logo, portada } = pagina.estado === 'listo' ? pagina.datos : {};
  return (
    <>
      {portada ? (
        <div className="space-y-2">
          <PortadaConLogo nombre={nombre} logo={logo} portada={portada} />
          {dia && <p className="text-sm text-suave">{dia}</p>}
        </div>
      ) : (
        <div className="flex items-center gap-3">
          {logo ? <Marca nombre={nombre} logo={logo} /> : <Iniciales nombre={nombre} />}
          <div className="min-w-0">
            <h1 className="text-2xl">{nombre}</h1>
            {dia && <p className="text-sm text-suave">{dia}</p>}
          </div>
        </div>
      )}
      {estado !== 'al_dia' && <Insignia estado={estado} />}
    </>
  );
}

function Cifra({ titulo, valor }: { titulo: string; valor: number | undefined }) {
  return (
    <div className="tarjeta px-4 py-3">
      <p className="text-sm text-suave">{titulo}</p>
      <p className="font-titulo text-3xl font-extrabold tabular-nums">{valor ?? '—'}</p>
    </div>
  );
}

/** Las cifras de un día normal; solo se piden cuando la barbería ya está configurada. */
function HoyDelDueno({
  barberia: { id, moneda },
  dia,
}: {
  barberia: PanelBarberia;
  dia: Recurso<DiaAgenda>;
}) {
  const [solicitudes] = useRecurso<CitaAgenda[]>(`/barberias/${id}/solicitudes`);
  const [clientes] = useRecurso<ListaClientes>(`/barberias/${id}/clientes`);
  return (
    <>
      <TarjetaHoy dia={dia} moneda={moneda} />
      <div className="grid grid-cols-2 gap-2.5">
        <Cifra
          titulo="Solicitudes"
          valor={solicitudes.estado === 'listo' ? solicitudes.datos.length : undefined}
        />
        <Cifra
          titulo="Clientes registrados"
          valor={clientes.estado === 'listo' ? clientes.datos.total : undefined}
        />
      </div>
    </>
  );
}

function DelDueno({ barberia }: { barberia: PanelBarberia }) {
  const { id, slug } = barberia;
  const [servicios, repetirServicios, recargarServicios] = useRecurso<Servicio[]>(`/barberias/${id}/servicios`);
  const [barberos, repetirBarberos] = useRecurso<Barbero[]>(`/barberias/${id}/barberos`);
  const [permisos] = useRecurso<Permiso[]>(`/barberias/${id}/permisos`);
  const [dia] = useRecurso<DiaAgenda>(`/barberias/${id}/agenda`);
  const [aviso, setAviso] = useState<string>();
  const confirmacion = useRef<HTMLDivElement>(null);
  // Al irse el formulario de sugeridos, la pantalla quedaría más abajo que la confirmación.
  useEffect(() => {
    if (aviso) confirmacion.current?.scrollIntoView?.({ block: 'center' });
  }, [aviso]);
  if (servicios.estado === 'error') {
    return <AvisoError codigo={servicios.codigo} reintentar={repetirServicios} />;
  }
  if (barberos.estado === 'error') {
    return <AvisoError codigo={barberos.codigo} reintentar={repetirBarberos} />;
  }
  if (servicios.estado === 'cargando' || barberos.estado === 'cargando') return <Cargando />;

  const conServicio = servicios.datos.filter((s) => s.activo).length;
  const activos = barberos.datos.filter((b) => b.activo);
  const faltan = activos.filter((b) => b.horario.length === 0).map((b) => b.nombre);
  const sinServicios = activos.filter((b) => b.servicios.length === 0).map((b) => b.nombre);
  const sinConfigurar =
    conServicio === 0 || activos.length === 0 || faltan.length > 0 || sinServicios.length > 0;
  const datos = dia.estado === 'listo' ? dia.datos : undefined;
  const hoyHay = datos && disponibles(datos);
  const porResponder =
    permisos.estado === 'listo' ? permisos.datos.filter((p) => p.estado === 'pendiente').length : 0;
  const ausencia =
    datos && permisos.estado === 'listo'
      ? proximaAusencia(permisos.datos, datos.hoy)
      : undefined;

  return (
    <section data-mas className="space-y-3">
      <Cabecera barberia={barberia} dia={datos && !sinConfigurar ? estadoDelDia(datos) : undefined} />
      <Prueba barberia={barberia} />
      <div ref={confirmacion} className="empty:hidden">
        <Hecho aviso={aviso} />
      </div>
      {sinConfigurar ? (
        <>
          <Pasos
            slug={slug}
            conServicio={conServicio}
            conBarbero={activos.length}
            faltan={faltan}
            sinServicios={sinServicios}
          />
          {servicios.datos.length === 0 && (
            <Sugeridos
              barberia={id}
              creados={(mensaje) => {
                setAviso(mensaje);
                recargarServicios();
              }}
            />
          )}
        </>
      ) : (
        <HoyDelDueno barberia={barberia} dia={dia} />
      )}
      <AvisosDelEquipo barberia={id} />
      <h2 className="pt-1 text-xl">Administrar</h2>
      <Mosaico>
        {!sinConfigurar && (
          <>
            <Baldosa
              a={`/b/${slug}/barberos`}
              Icono={Users}
              titulo="Barberos"
              detalle={hoyHay ? `${hoyHay.hoy} de ${hoyHay.total} hoy` : cuantos(activos.length, 'activo')}
            />
            <Baldosa
              a={`/b/${slug}/servicios`}
              Icono={Scissors}
              titulo="Servicios"
              detalle={cuantos(conServicio, 'activo')}
            />
          </>
        )}
        <Baldosa a={`/b/${slug}/clientes`} Icono={Contact} titulo="Clientes" detalle="Fichas e historial" />
        <Baldosa
          a={`/b/${slug}/calificaciones`}
          Icono={Star}
          titulo="Calificaciones"
          detalle="Lo que dicen"
        />
        <Baldosa
          a={`/b/${slug}/permisos`}
          Icono={CalendarDays}
          titulo="Permisos"
          detalle={
            ausencia
              ? `${ausencia.barbero?.split(' ')[0] ?? 'Todos'}, ${diaCorto(ausencia.desde)}`
              : 'Festivos y salidas'
          }
        >
          {porResponder > 0 && (
            <span className="insignia-aviso mt-1 inline-flex items-center gap-1 rounded-full border-2 border-current px-2 text-xs font-bold">
              <Clock aria-hidden size={12} />
              {porResponder} por responder
            </span>
          )}
        </Baldosa>
        <Baldosa a={`/b/${slug}/mi-pagina`} Icono={Store} titulo="Mi página" detalle="Cómo te ve el cliente" />
        <Baldosa a={`/b/${slug}/caja`} Icono={Wallet} titulo="Caja" detalle="Cobros y comisiones" />
        <Baldosa a={`/b/${slug}/reportes`} Icono={ChartColumn} titulo="Reportes" detalle="Semana y mes" />
        <Baldosa a={`/b/${slug}/fidelidad`} Icono={Gift} titulo="Fidelidad" detalle="Premios y cumpleaños" />
        <Baldosa a={`/b/${slug}/invitar`} Icono={Send} titulo="Por invitar" detalle="Quién debe volver" />
        <Baldosa a={`/b/${slug}/ajustes`} Icono={SlidersHorizontal} titulo="Ajustes" detalle="WhatsApp y citas" />
        <Baldosa a="/ayuda" Icono={CircleHelp} titulo="Ayuda" detalle="Cómo se hace" />
      </Mosaico>
      <BotonInstalar />
    </section>
  );
}

function DelBarbero({ barberia }: { barberia: PanelBarberia }) {
  const { id, slug, moneda } = barberia;
  const [barberos] = useRecurso<Barbero[]>(`/barberias/${id}/barberos`);
  const [permisos] = useRecurso<Permiso[]>(`/barberias/${id}/permisos`);
  const [dia] = useRecurso<DiaAgenda>(`/barberias/${id}/agenda`);
  const mio = barberos.estado === 'listo' ? barberos.datos.find((b) => b.es_mio) : undefined;
  const deHoy = mio?.horario.find((j) => j.dia === hoy());
  const esperando =
    permisos.estado === 'listo' && permisos.datos.some((p) => p.es_mio && p.estado === 'pendiente');

  return (
    <section data-mas className="space-y-3">
      <Cabecera barberia={barberia} dia={dia.estado === 'listo' ? estadoDelDia(dia.datos) : undefined} />
      <TarjetaHoy
        dia={dia}
        moneda={moneda}
        turnoPropio={!mio ? '—' : deHoy ? turno(deHoy) : 'Libre'}
      />
      <AvisosDelEquipo barberia={id} />
      <Mosaico>
        <Baldosa a={`/b/${slug}/horario`} Icono={CalendarDays} titulo="Mi horario" detalle="Tus días y horas" />
        <Baldosa a={`/b/${slug}/permisos`} Icono={Clock} titulo="Mis permisos" detalle="Pedir y ver respuestas">
          {esperando && <EstadoPermiso estado="pendiente" />}
        </Baldosa>
        {dia.estado === 'listo' && dia.datos.caja && (
          <Baldosa a={`/b/${slug}/mi-caja`} Icono={Wallet} titulo="Mi caja" detalle="Por cobrar" />
        )}
        <Baldosa a={`/b/${slug}/reportes`} Icono={ChartColumn} titulo="Mis ingresos" detalle="Semana y mes" />
        <Baldosa
          a={`/b/${slug}/calificaciones`}
          Icono={Star}
          titulo="Mis calificaciones"
          detalle="Lo que dicen de ti"
        />
        <Baldosa a={`/b/${slug}/perfil`} Icono={User} titulo="Mi perfil" detalle="Foto y redes" />
        <Baldosa a={`/b/${slug}/servicios`} Icono={Scissors} titulo="Servicios" detalle="Precios y duración" />
        <Baldosa a="/ayuda" Icono={CircleHelp} titulo="Ayuda" detalle="Cómo se hace" />
      </Mosaico>
      <BotonInstalar />
    </section>
  );
}
