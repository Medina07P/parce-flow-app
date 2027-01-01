import { CircleAlert, Clock, EyeOff } from 'lucide-react';
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { Link, Navigate, useLocation, useNavigate, useParams, useSearchParams } from 'react-router';
import { claveNueva } from '../../api/clave';
import type { ErrorApi } from '../../api/cliente';
import type {
  Barbero,
  CitaAgenda,
  ClienteSugerido,
  DiaAgenda,
  PanelBarberia,
  PeticionCita,
  PeticionMover,
  Servicio,
} from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import {
  conPendientes,
  encolar,
  idLocal,
  resolver,
  useCola,
  type Pendiente,
} from '../../sinConexion/cola';
import { Opcion } from '../../componentes/campos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Volver } from '../../componentes/Volver';
import { hora12 } from '../horario/horas';
import { ConBarberia } from '../panel/ConBarberia';
import type { Resuelta } from '../permisos/libres';
import { diaCerca } from '../permisos/textos';
import { fechaLarga, noCabe, pesos, totales } from '../reserva/textos';
import { horasSugeridas, problema as revisarHora } from './agendar';
import { Boleta } from './Boleta';
import { colorDe, Punto } from './Columna';
import type { Llegada } from './Agenda';
import { Sugeridos } from './Sugeridos';
import {
  celularLegible,
  celularValido,
  minutos,
  otroDia,
  serviciosDe,
  textoHora,
  veces,
} from './textos';
import { useFaltas } from './useFaltas';
import { useSugeridos } from './useSugeridos';

const DIAS_AGENDA = 365;
/** Las horas que se ven antes de pedir más. */
const A_LA_VISTA = 8;

/** Lo que el server dice cuando el día cambió mientras se llenaba el formulario. */
const CHOQUES: Record<string, string> = {
  franja_ocupada: 'Alguien acaba de tomar esa hora. Elige otra.',
  fuera_de_horario: 'Esa hora quedó fuera del horario. Revisa y vuelve a guardar.',
  cita_cambio: 'Esta cita cambió mientras la editabas. Así quedó; revisa y vuelve a guardar.',
};

export function NuevaCita() {
  return <ConBarberia sinMenu>{(barberia) => <Cargada barberia={barberia} />}</ConBarberia>;
}

export function ReprogramarCita() {
  return <ConBarberia sinMenu>{(barberia) => <Mover barberia={barberia} />}</ConBarberia>;
}

/** Si la cita cambió mientras se editaba, se vuelve a empezar con lo que quedó. */
function Mover({ barberia }: { barberia: PanelBarberia }) {
  const { cid } = useParams();
  const [vez, setVez] = useState({ n: 0, choque: '' });
  return (
    <Cargada
      key={vez.n}
      barberia={barberia}
      cid={cid}
      choque={vez.choque}
      volverACargar={(choque) => setVez((antes) => ({ n: antes.n + 1, choque }))}
    />
  );
}

interface PropsCargada {
  barberia: PanelBarberia;
  /** La cita que se mueve; sin ella, es una nueva. */
  cid?: string;
  choque?: string;
  volverACargar?: (choque: string) => void;
}

/** Trae lo que el formulario necesita: catálogo, equipo y el día elegido. */
function Cargada({ barberia, cid, choque, volverACargar }: PropsCargada) {
  const [busqueda] = useSearchParams();
  const cola = useCola();
  // Una alta que el servidor no aceptó y se va a corregir.
  const pendiente = cid
    ? undefined
    : cola.find((p) => p.clave === busqueda.get('pendiente') && p.tipo === 'crear');
  // La cita tal como estaba al abrir: es lo que se manda como «visto».
  const [original, setOriginal] = useState<CitaAgenda | null>();
  const [elegida, setElegida] = useState(busqueda.get('fecha') ?? undefined);
  const [servicios, repetirServicios] = useRecurso<Servicio[]>(
    `/barberias/${barberia.id}/servicios`,
  );
  const [barberos, repetirBarberos] = useRecurso<Barbero[]>(`/barberias/${barberia.id}/barberos`);
  const [dia, repetirDia, recargarDia] = useRecurso<DiaAgenda>(
    `/barberias/${barberia.id}/agenda${elegida ? `?fecha=${elegida}` : ''}`,
  );

  if (servicios.estado === 'error') {
    return <AvisoError codigo={servicios.codigo} reintentar={repetirServicios} />;
  }
  if (barberos.estado === 'error') {
    return <AvisoError codigo={barberos.codigo} reintentar={repetirBarberos} />;
  }
  if (dia.estado === 'error') return <AvisoError codigo={dia.codigo} reintentar={repetirDia} />;
  if (servicios.estado === 'cargando' || barberos.estado === 'cargando') return <Cargando />;
  if (dia.estado === 'cargando') return <Cargando />;
  if (!dia.datos.permisos.agendar) return <Navigate to={`/b/${barberia.slug}/panel`} replace />;

  if (cid && original === undefined) {
    const cita = dia.datos.citas.find((c) => c.id === cid);
    const abierta = cita?.estado === 'reservada' || cita?.estado === 'confirmada';
    setOriginal(abierta ? cita : null);
    // No se mueve hacia atrás: una de un día pasado se ofrece desde hoy.
    if (abierta && cita.fecha < dia.datos.hoy) setElegida(dia.datos.hoy);
    return <Cargando />;
  }
  if (original === null) return <YaCambio slug={barberia.slug} />;

  // La cita conserva sus servicios, con su duración y precio, aunque ya no se ofrezcan.
  const suyos = original ? serviciosDe(original) : [];
  const catalogo = servicios.datos
    .filter((s) => s.activo || suyos.some((suyo) => suyo.id === s.id))
    .map((s) => {
      const suyo = suyos.find((x) => x.id === s.id);
      return suyo ? { ...s, duracion_min: suyo.duracion_min, precio: suyo.precio } : s;
    });

  return (
    <Formulario
      barberia={barberia}
      original={original}
      choqueInicial={choque}
      volverACargar={volverACargar}
      servicios={catalogo}
      barberos={barberos.datos.filter((b) => b.activo || b.id === original?.barbero_id)}
      dia={conPendientes(dia.datos, barberia.id, cola)}
      pendiente={pendiente}
      fecha={elegida ?? dia.datos.hoy}
      cambiarFecha={setElegida}
      recargar={recargarDia}
    />
  );
}

function YaCambio({ slug }: { slug: string }) {
  return (
    <section data-agenda className="space-y-3">
      <h1 className="text-2xl">Esta cita ya cambió</h1>
      <p>La cancelaron, la marcaron o quedó en otro día. Búscala en la agenda.</p>
      <Link to={`/b/${slug}/panel`} className="boton w-full">
        Ir a la agenda
      </Link>
    </section>
  );
}

interface Props {
  barberia: PanelBarberia;
  original?: CitaAgenda;
  pendiente?: Pendiente;
  choqueInicial?: string;
  volverACargar?: (choque: string) => void;
  servicios: Servicio[];
  barberos: Barbero[];
  /** El último día que llegó; puede ser el anterior mientras carga el elegido. */
  dia: DiaAgenda;
  fecha: string;
  cambiarFecha: (fecha: string) => void;
  recargar: () => void;
}

interface Campos {
  /** En el orden en que se marcaron. */
  servicios: string[];
  barbero: string;
  minuto: number | null;
  nombre: string;
  apellido: string;
  celular: string;
  autoriza: boolean;
  nota: string;
}

type Errores = Partial<
  Record<'servicios' | 'barbero' | 'minuto' | 'nombre' | 'celular' | 'autoriza', string>
>;

function inicial(
  busqueda: URLSearchParams,
  original?: CitaAgenda,
  pendiente?: Pendiente,
): Campos {
  if (pendiente?.tipo === 'crear') {
    const c = pendiente.cuerpo;
    return {
      servicios: c.servicios?.length ? c.servicios : c.servicio_id ? [c.servicio_id] : [],
      barbero: c.barbero_id,
      minuto: null,
      nombre: c.nombre,
      apellido: c.apellido ?? '',
      celular: c.celular ?? '',
      autoriza: c.autoriza ?? false,
      nota: c.nota ?? '',
    };
  }
  const hora = original?.hora ?? busqueda.get('hora');
  return {
    servicios: original ? serviciosDe(original).map((s) => s.id) : [],
    barbero: original?.barbero_id ?? busqueda.get('barbero') ?? '',
    minuto: hora && /^\d\d:\d\d$/.test(hora) ? minutos(hora) : null,
    nombre: '',
    apellido: '',
    celular: '',
    autoriza: false,
    nota: '',
  };
}

function Formulario({
  barberia,
  dia,
  fecha,
  cambiarFecha,
  recargar,
  original,
  pendiente,
  choqueInicial,
  volverACargar,
  ...catalogo
}: Props) {
  const [busqueda] = useSearchParams();
  const navegar = useNavigate();
  // Si se llegó desde las citas de un permiso, se vuelve allí con lo ya resuelto.
  const permiso = busqueda.get('permiso');
  const citasDelPermiso = permiso && `/b/${barberia.slug}/permisos/${permiso}/citas`;
  const previo = useLocation().state as { resueltas?: Resuelta[] } | null;
  const [f, setF] = useState(() => inicial(busqueda, original, pendiente));
  const [errores, setErrores] = useState<Errores>({});
  const [choque, setChoque] = useState(choqueInicial ?? '');
  const [todas, setTodas] = useState(false);
  const [intento, setIntento] = useState(0);
  const { enviar, enviando, error, olvidar } = useEnvio();
  const claves = useRef(new Map<string, string>());
  const formulario = useRef<HTMLFormElement>(null);
  const faltas = useFaltas(barberia.id, original ? '' : f.celular);
  // En qué campo se está escribiendo para buscar, y si los datos vienen de un cliente elegido.
  const [buscando, setBuscando] = useState<'nombre' | 'celular' | null>(null);
  const [elegido, setElegido] = useState(false);
  const puedeBuscar = !original && dia.permisos.ver_celular;
  const sugeridos = useSugeridos(
    barberia.id,
    puedeBuscar && buscando ? f[buscando] : '',
  );

  function elegirCliente(c: ClienteSugerido) {
    cambiar({
      nombre: c.nombre,
      apellido: c.apellido,
      celular: c.celular.replace(/^\+57(?=\d{10}$)/, ''),
      autoriza: true,
    });
    setBuscando(null);
    setElegido(true);
  }

  const dueno = barberia.rol === 'dueno';
  const { hoy } = dia;
  const llegando = dia.fecha !== fecha;
  // Su barbero lo atiende con sus servicios, aunque ya no los tenga en la ficha.
  const suyos = original ? serviciosDe(original).map((s) => s.id) : [];
  const loAtiende = (b: Barbero, id: string) =>
    b.servicios.includes(id) || (b.id === original?.barbero_id && suyos.includes(id));
  const atiendeTodos = (b: Barbero, ids: string[]) => ids.every((id) => loAtiende(b, id));
  // El barbero solo agenda en su agenda: la única ficha que le llega.
  const idBarbero = dueno ? f.barbero : (catalogo.barberos[0]?.id ?? '');
  const servicios = catalogo.servicios.filter((s) =>
    catalogo.barberos.some((b) => loAtiende(b, s.id)),
  );
  const marcados = f.servicios
    .map((id) => servicios.find((s) => s.id === id))
    .filter((s) => s !== undefined);
  const haySer = marcados.length > 0;
  const total = totales(marcados);
  const nombres = marcados.map((s) => s.nombre).join(' + ');
  const quienes = catalogo.barberos.filter((b) => atiendeTodos(b, f.servicios));
  const barbero = quienes.find((b) => b.id === idBarbero);
  const columna = llegando ? undefined : dia.barberos.find((c) => c.id === barbero?.id);
  const problema =
    columna && haySer && f.minuto !== null
      ? revisarHora(columna, dia.citas, f.minuto, total.duracion_min, original?.id)
      : null;

  function cambiar(cambio: Partial<Campos>) {
    setF((antes) => ({ ...antes, ...cambio }));
    setErrores((antes) => {
      const quedan = { ...antes };
      for (const clave of Object.keys(cambio)) delete quedan[clave as keyof Errores];
      return quedan;
    });
    setChoque('');
    olvidar();
  }

  // Sin señal solo hay guardados los siete días siguientes.
  const tope = otroDia(hoy, navigator.onLine ? DIAS_AGENDA : 7);

  const elegirDia = (nueva: string) => {
    cambiarFecha(nueva < hoy ? hoy : nueva > tope ? tope : nueva);
    setChoque('');
    olvidar();
  };

  // Al no dejar guardar, lleva a lo primero que falta.
  useEffect(() => {
    if (!intento) return;
    const mal = formulario.current?.querySelector<HTMLElement>('[data-mal], [role="alert"]');
    mal?.scrollIntoView?.({ block: 'center' });
    mal?.querySelector<HTMLElement>('input, textarea')?.focus({ preventScroll: true });
  }, [intento]);

  function revisar(): Errores {
    const e: Errores = {};
    if (!haySer) e.servicios = 'Elige un servicio.';
    if (!barbero) e.barbero = 'Elige quién atiende.';
    if (f.minuto === null) e.minuto = 'Elige una hora.';
    if (original) return e;
    if (!f.nombre.trim()) e.nombre = 'Escribe el nombre.';
    const celular = f.celular.trim();
    if (celular && !celularValido(celular)) {
      e.celular = 'El celular tiene 10 dígitos y empieza por 3.';
    }
    if (celular && !f.autoriza) e.autoriza = 'Marca la autorización o borra el celular.';
    return e;
  }

  async function guardar() {
    const faltan = revisar();
    setErrores(faltan);
    setChoque('');
    const grave = problema && 'grave' in problema;
    if (Object.keys(faltan).length || grave || llegando) {
      setIntento((n) => n + 1);
      return;
    }
    const turno = {
      barbero_id: barbero!.id,
      servicios: marcados.map((s) => s.id),
      fecha,
      hora: textoHora(f.minuto!),
      fuera_de_horario: problema !== null,
    };
    const cuerpo: PeticionCita | PeticionMover = original
      ? {
          ...turno,
          visto: {
            estado: original.estado,
            barbero_id: original.barbero_id,
            fecha: original.fecha,
            hora: original.hora,
          },
        }
      : {
          ...turno,
          nombre: f.nombre.trim(),
          apellido: f.apellido.trim(),
          celular: f.celular.trim(),
          autoriza: f.celular.trim() !== '' && f.autoriza,
          nota: f.nota.trim(),
        };
    // La que se corrige puede ser de un día que ya pasó.
    if (pendiente) (cuerpo as PeticionCita).sin_conexion = true;
    // La clave va con el contenido: reintentar la repite y un cambio usa otra.
    const contenido = JSON.stringify(cuerpo);
    const clave = claves.current.get(contenido) ?? claveNueva();
    claves.current.set(contenido, clave);
    let motivo: ErrorApi | undefined;
    const volver = (llegada: Llegada) =>
      navegar(`/b/${barberia.slug}/panel?fecha=${fecha}`, { replace: true, state: llegada });
    const quedo = await enviar<CitaAgenda>(
      `/barberias/${barberia.id}/citas${original ? `/${original.id}` : ''}`,
      {
        metodo: original ? 'PUT' : 'POST',
        cuerpo,
        cabeceras: { 'Idempotency-Key': clave },
        espera: 15000,
      },
      (fallo) => {
        motivo = fallo;
        const texto = CHOQUES[fallo.codigo];
        if (!texto) return;
        window.scrollTo(0, 0);
        if (fallo.codigo === 'cita_cambio' && volverACargar) return volverACargar(texto);
        setChoque(texto);
        setF((antes) => ({ ...antes, minuto: null }));
        recargar();
      },
    );
    if (!quedo) {
      // Mover una cita pide señal; anotarla, no.
      if (original || motivo?.codigo !== 'sin_conexion') return;
      olvidar();
      encolar(porSubir(cuerpo as PeticionCita, clave), pendiente?.clave);
      return volver({
        aviso: 'Guardada en el celular. Falta subirla.',
        barbero: turno.barbero_id,
      });
    }
    if (pendiente) resolver(pendiente.clave, quedo);
    if (citasDelPermiso) {
      const que = `Pasó a ${diaCerca(quedo.fecha, hoy)}, ${hora12(quedo.hora)}`;
      const resueltas = [
        ...(previo?.resueltas ?? []).filter((r) => r.cita.id !== quedo.id),
        { cita: quedo, que },
      ];
      const movida = quedo.celular ? quedo : undefined;
      navegar(citasDelPermiso, {
        replace: true,
        state: { aviso: 'Cita reprogramada', resueltas, movida },
      });
      return;
    }
    volver({
      aviso: original ? 'Cita reprogramada' : 'Cita agendada',
      barbero: turno.barbero_id,
      movida: original && quedo.celular ? quedo : undefined,
    });
  }

  /** Lo que se guarda en el celular, con la cita como se verá mientras tanto. */
  function porSubir(cuerpo: PeticionCita, clave: string): Pendiente {
    const numero = f.celular.replace(/[\s()-]/g, '');
    return {
      tipo: 'crear',
      clave,
      barberia: barberia.id,
      cuerpo,
      cita: {
        id: idLocal(clave),
        barbero_id: cuerpo.barbero_id,
        servicio_id: marcados[0].id,
        servicios: marcados.map(({ id, nombre, duracion_min, precio }) => ({
          id,
          nombre,
          duracion_min,
          precio,
        })),
        fecha: cuerpo.fecha,
        hora: cuerpo.hora,
        duracion_min: total.duracion_min,
        ocupa_min: total.duracion_min,
        servicio: nombres,
        precio: total.precio,
        nombre: cuerpo.nombre,
        apellido: cuerpo.apellido ?? '',
        nota: cuerpo.nota ?? '',
        celular: numero ? (numero.startsWith('+') ? numero : `+57${numero}`) : undefined,
        estado: 'confirmada',
        en_permiso: false,
        asiste: false,
        en_caja: false,
        inasistencias: 0,
      },
    };
  }

  const manana = otroDia(hoy, 1);
  const cuando = fecha === hoy ? 'Hoy' : fecha === manana ? 'Mañana' : fechaLarga(fecha);

  return (
    <section data-agenda data-ancha={!original || undefined} className="space-y-4">
      <Volver a={citasDelPermiso || `/b/${barberia.slug}/panel?fecha=${fecha}`} state={previo}>
        {citasDelPermiso ? 'Citas en el permiso' : 'Agenda'}
      </Volver>
      <h1 className="text-2xl">{original ? 'Reprogramar' : 'Nueva cita'}</h1>
      {choque && (
        <Caja tono="peligro" rol="alert">
          {choque}
        </Caja>
      )}
      <form
        ref={formulario}
        noValidate
        // Con la boleta fija, lo enfocado no debe quedar detrás de ella.
        className={`grid gap-5 **:scroll-mb-80 ${original ? '' : 'min-[900px]:grid-cols-2 min-[900px]:gap-x-8'}`}
        onSubmit={(e) => {
          e.preventDefault();
          void guardar();
        }}
      >
        <div className="grid min-w-0 content-start gap-5">
          {original && (
            <p className="break-words">
              <b className="block">
                {original.nombre} {original.apellido}
              </b>
              <span className="text-sm text-suave">
                {original.celular
                  ? `${celularLegible(original.celular)}. `
                  : dia.permisos.ver_celular && 'Sin celular. '}
                Los datos del cliente no cambian.
              </span>
            </p>
          )}
          <Grupo titulo="Servicio" error={errores.servicios} id="e-servicio">
            <div className="grid grid-cols-[repeat(auto-fill,minmax(min(100%,9rem),1fr))] gap-2">
              {servicios.map((s) => {
                const marcado = f.servicios.includes(s.id);
                return (
                  <Opcion
                    key={s.id}
                    type="checkbox"
                    name="servicio"
                    checked={marcado}
                    disabled={!marcado && noCabe(marcados, s)}
                    onChange={() => {
                      const nuevos = marcado
                        ? f.servicios.filter((id) => id !== s.id)
                        : [...f.servicios, s.id];
                      const sigue = catalogo.barberos.some(
                        (b) => b.id === f.barbero && atiendeTodos(b, nuevos),
                      );
                      cambiar({ servicios: nuevos, barbero: sigue ? f.barbero : '' });
                    }}
                  >
                    <span className="min-w-0 py-1.5 leading-tight break-words">
                      {s.nombre}
                      <span className="block text-sm font-normal">
                        {s.duracion_min} min · {pesos(s.precio, barberia.moneda)}
                      </span>
                    </span>
                  </Opcion>
                );
              })}
            </div>
            {!servicios.length && (
              <p className="text-sm text-suave">No hay servicios para agendar.</p>
            )}
          </Grupo>

          {dueno && (
            <Grupo titulo="Barbero" error={errores.barbero} id="e-barbero">
              <div className="flex flex-wrap gap-2">
                {quienes.map((b) => (
                  <Opcion
                    key={b.id}
                    type="radio"
                    name="barbero"
                    checked={f.barbero === b.id}
                    onChange={() => cambiar({ barbero: b.id })}
                  >
                    <Punto color={b.color} />
                    <span className="min-w-0 break-words">{b.nombre}</span>
                  </Opcion>
                ))}
              </div>
              {marcados.length > 1 && !quienes.length ? (
                <p className="text-sm text-suave">
                  Ningún barbero hace esos servicios juntos. Agéndalos por separado.
                </p>
              ) : (
                haySer &&
                quienes.length < catalogo.barberos.length && (
                  <p className="mt-1 text-sm text-suave">
                    Solo quienes hacen {nombres.toLowerCase()}.
                  </p>
                )
              )}
            </Grupo>
          )}

          <Grupo titulo="Día">
            <div className="flex flex-wrap items-center gap-2">
              {[
                [hoy, 'Hoy'],
                [manana, 'Mañana'],
              ].map(([valor, texto]) => (
                <Opcion
                  key={texto}
                  type="radio"
                  name="cuando"
                  checked={fecha === valor}
                  onChange={() => elegirDia(valor)}
                >
                  {texto}
                </Opcion>
              ))}
              <input
                type="date"
                aria-label="Otro día"
                className="campo w-auto min-w-38 flex-1"
                min={hoy}
                max={tope}
                value={fecha}
                onChange={(e) => e.target.value && elegirDia(e.target.value)}
              />
            </div>
          </Grupo>

          <Grupo titulo="Hora" error={errores.minuto} id="e-minuto">
            {!haySer || !barbero ? (
              <p className="text-sm text-suave">
                Elige el servicio y el barbero para ver las horas libres.
              </p>
            ) : !columna ? (
              <Cargando />
            ) : (
              <Horas
                libres={horasSugeridas(
                  columna,
                  dia.citas,
                  total.duracion_min,
                  fecha === hoy ? alCinco(dia.ahora) : 0,
                  original?.id,
                )}
                ahora={!original && fecha === hoy ? alCinco(dia.ahora) : null}
                elegida={f.minuto}
                elegir={(minuto) => cambiar({ minuto })}
                todas={todas}
                verTodas={() => setTodas(!todas)}
              />
            )}
            <label className="mt-2.5 flex flex-wrap items-center gap-x-3 gap-y-2">
              <span className="text-sm font-medium">Otra hora</span>
              <input
                type="time"
                step={300}
                className="campo w-auto min-w-32 flex-1"
                value={f.minuto === null ? '' : textoHora(f.minuto)}
                onChange={(e) =>
                  cambiar({ minuto: e.target.value ? minutos(e.target.value) : null })
                }
              />
            </label>
          </Grupo>

          {problema &&
            ('grave' in problema ? (
              <Caja tono="peligro" rol="alert" ayuda="Elige otra hora para guardar.">
                {problema.grave}
              </Caja>
            ) : (
              <Caja tono="alerta" rol="status" ayuda="Puedes guardarla si ya lo hablaste.">
                {problema.aviso}
              </Caja>
            ))}
        </div>

        {!original && (
          <div className="grid min-w-0 content-start gap-5">
            <div className="grid grid-cols-[repeat(auto-fit,minmax(min(100%,10rem),1fr))] gap-3">
              <Texto
                etiqueta="Nombre"
                error={errores.nombre}
                id="e-nombre"
                value={f.nombre}
                maxLength={80}
                cambiar={(nombre) => {
                  setBuscando('nombre');
                  cambiar({ nombre });
                }}
              />
              <Texto
                etiqueta="Apellido"
                opcional
                value={f.apellido}
                maxLength={80}
                cambiar={(apellido) => cambiar({ apellido })}
              />
            </div>
            {buscando === 'nombre' && <Sugeridos lista={sugeridos} elegir={elegirCliente} />}
            <Texto
              etiqueta="Celular"
              opcional
              type="tel"
              inputMode="tel"
              error={errores.celular}
              id="e-celular"
              value={f.celular}
              maxLength={20}
              cambiar={(celular) => {
                setBuscando('celular');
                // Otro número no trae la autorización del cliente elegido.
                cambiar({ celular, ...(elegido && { autoriza: false }) });
                setElegido(false);
              }}
            />
            {buscando === 'celular' && <Sugeridos lista={sugeridos} elegir={elegirCliente} />}
            {faltas > 0 && (
              <p role="status" className="-mt-3 flex gap-1.5 text-sm font-bold text-peligro">
                <EyeOff aria-hidden size={16} className="mt-0.5 shrink-0" />
                {`Este cliente no asistió ${veces(faltas)}.`}
              </p>
            )}
            {f.celular.trim() && (
              <div data-mal={errores.autoriza ? '' : undefined}>
                <label className="flex min-h-11 cursor-pointer items-start gap-3 font-medium">
                  <input
                    type="checkbox"
                    className="size-6 shrink-0 accent-acento"
                    checked={f.autoriza}
                    aria-describedby={errores.autoriza ? 'e-autoriza' : undefined}
                    onChange={(e) => cambiar({ autoriza: e.target.checked })}
                  />
                  <span>El cliente autoriza guardar sus datos</span>
                </label>
                <Falta id="e-autoriza" texto={errores.autoriza} />
              </div>
            )}
            <label className="block font-bold">
              Nota <span className="text-sm font-normal text-suave">(opcional)</span>
              <textarea
                rows={2}
                maxLength={200}
                className="campo mt-1 block resize-y py-2.5"
                value={f.nota}
                onChange={(e) => cambiar({ nota: e.target.value })}
              />
            </label>
          </div>
        )}

        <Boleta
          color={barbero && colorDe(barbero.color)}
          minuto={f.minuto}
          nombre={
            original
              ? `${original.nombre} ${original.apellido}`
              : `${f.nombre} ${f.apellido}`.trim() || 'Sin nombre todavía'
          }
          ancha={!original}
          detalle={
            haySer
              ? `${nombres}, ${total.duracion_min} min · ${pesos(total.precio, barberia.moneda)}`
              : 'Sin servicio'
          }
          cuando={barbero ? `${cuando} con ${barbero.nombre}` : cuando}
          problema={problema}
          boton={textoBoton(!!original, problema !== null && 'aviso' in problema)}
          enviando={enviando}
          error={error && !CHOQUES[error.codigo] ? error : null}
        />
      </form>
    </section>
  );
}

function textoBoton(mover: boolean, aviso: boolean) {
  if (aviso) return mover ? 'Mover de todas formas' : 'Agendar de todas formas';
  return mover ? 'Guardar cambio' : 'Agendar cita';
}

/** El múltiplo de 5 anterior. */
const alCinco = (hora: string) => Math.floor(minutos(hora) / 5) * 5;

interface PropsHoras {
  libres: number[];
  ahora: number | null;
  elegida: number | null;
  elegir: (minuto: number) => void;
  todas: boolean;
  verTodas: () => void;
}

function Horas({ libres, ahora, elegida, elegir, todas, verTodas }: PropsHoras) {
  const lista = ahora === null ? libres : [ahora, ...libres.filter((h) => h !== ahora)];
  if (!lista.length) {
    return <p className="text-sm text-suave">No quedan horas libres ese día para este servicio.</p>;
  }
  const demas = lista.length - A_LA_VISTA;
  return (
    <>
      <div className="grid grid-cols-[repeat(auto-fill,minmax(5.5rem,1fr))] gap-2">
        {(todas ? lista : lista.slice(0, A_LA_VISTA)).map((h) => {
          const [reloj, ...franja] = hora12(textoHora(h)).split(' ');
          return (
            <button
              key={h}
              type="button"
              aria-label={`${h === ahora ? 'Ahora, ' : ''}${hora12(textoHora(h))}`}
              aria-pressed={h === elegida}
              onClick={() => elegir(h)}
              className="min-h-11 cursor-pointer rounded-full border-2 border-borde bg-superficie font-medium tabular-nums aria-pressed:border-texto aria-pressed:bg-texto aria-pressed:font-bold aria-pressed:text-fondo"
            >
              {h === ahora ? (
                'Ahora'
              ) : (
                <>
                  {reloj} <span className="text-xs">{franja.join(' ')}</span>
                </>
              )}
            </button>
          );
        })}
      </div>
      {demas > 0 && (
        <button
          type="button"
          className="mt-1 min-h-11 cursor-pointer font-bold text-acento"
          onClick={verTodas}
        >
          {todas ? 'Ver menos horas' : `Ver ${demas} horas más`}
        </button>
      )}
    </>
  );
}

/** El error de un campo, debajo de él. */
function Falta({ id, texto }: { id: string; texto?: string }) {
  if (!texto) return null;
  return (
    <p id={id} className="mt-1 flex gap-1.5 text-sm font-medium text-peligro">
      <CircleAlert aria-hidden size={16} className="mt-0.5 shrink-0" />
      {texto}
    </p>
  );
}

function Grupo({
  titulo,
  error,
  id,
  children,
}: {
  titulo: string;
  error?: string;
  id?: string;
  children: ReactNode;
}) {
  return (
    <fieldset
      className="min-w-0"
      data-mal={error ? '' : undefined}
      aria-describedby={error ? id : undefined}
    >
      <legend className="mb-1.5 font-bold">{titulo}</legend>
      {children}
      {id && <Falta id={id} texto={error} />}
    </fieldset>
  );
}

function Texto({
  etiqueta,
  opcional,
  error,
  id,
  cambiar,
  ...props
}: {
  etiqueta: string;
  opcional?: boolean;
  error?: string;
  id?: string;
  value: string;
  maxLength: number;
  type?: string;
  inputMode?: 'tel';
  cambiar: (valor: string) => void;
}) {
  return (
    <div className="min-w-0" data-mal={error ? '' : undefined}>
      <label className="block font-bold">
        {etiqueta}
        {opcional && <span className="text-sm font-normal text-suave"> (opcional)</span>}
        <input
          {...props}
          autoComplete="off"
          className={`campo mt-1 block ${error ? 'border-peligro' : ''}`}
          aria-invalid={error ? true : undefined}
          aria-describedby={error ? id : undefined}
          onChange={(e) => cambiar(e.target.value)}
        />
      </label>
      {id && <Falta id={id} texto={error} />}
    </div>
  );
}

const ICONOS = { peligro: CircleAlert, alerta: Clock };

function Caja({
  tono,
  rol,
  ayuda,
  children,
}: {
  tono: 'peligro' | 'alerta';
  rol: 'alert' | 'status';
  ayuda?: string;
  children: ReactNode;
}) {
  const Icono = ICONOS[tono];
  return (
    <div
      role={rol}
      className={`flex gap-2.5 rounded-2xl border-2 border-current px-3.5 py-3 font-bold ${tono === 'peligro' ? 'text-peligro' : 'text-alerta'}`}
    >
      <Icono aria-hidden size={18} className="mt-0.5 shrink-0" />
      <p className="min-w-0">
        {children}
        {ayuda && <span className="block text-sm font-normal text-texto">{ayuda}</span>}
      </p>
    </div>
  );
}
