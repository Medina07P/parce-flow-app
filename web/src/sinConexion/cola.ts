import { useSyncExternalStore } from 'react';
import { ErrorApi, type Opciones } from '../api/cliente';
import type { CitaAgenda, DiaAgenda, EstadoCita, Medio, PeticionCita } from '../api/tipos';
import { minutos } from '../features/agenda/textos';
import { guardar, leer } from './almacen';
import { ponerEnCopia } from './copias';

/** Lo hecho sin conexión, en el orden en que se creó (spec 07e). */
const COLA = 'cola';

export type Pendiente = {
  clave: string;
  barberia: string;
  /** Al crear, la cita provisional; al marcar, como se veía antes. */
  cita: CitaAgenda;
  /** El servidor no lo aceptó: espera a que la persona decida. */
  rechazo?: { codigo: string; campo?: string };
} & (
  | { tipo: 'crear'; cuerpo: PeticionCita }
  | { tipo: 'estado'; hacia: EstadoCita; tocado?: number }
  | { tipo: 'pago'; medio: Medio }
);

export type CitaVista = CitaAgenda & { por_subir?: boolean };

export const idLocal = (clave: string) => `local:${clave}`;
export const esLocal = (id: string) => id.startsWith('local:');

const marcada = (e: EstadoCita) => e === 'completada' || e === 'no_asistio';

/** La asistencia y deshacerla. Lo demás pide señal. */
export const puedeSinConexion = (desde: EstadoCita, hacia: EstadoCita) =>
  marcada(hacia) || (hacia === 'confirmada' && marcada(desde));

const oyentes = new Set<() => void>();
export function suscribirCola(alCambiar: () => void) {
  oyentes.add(alCambiar);
  return () => void oyentes.delete(alCambiar);
}

const VACIA: Pendiente[] = [];
let memoria: { texto: string; cola: Pendiente[] } = { texto: '[]', cola: VACIA };

/** Devuelve el mismo arreglo mientras no cambie, como pide `useSyncExternalStore`. */
export function leerCola(): Pendiente[] {
  const cola = leer<Pendiente[]>(COLA) ?? VACIA;
  const texto = JSON.stringify(cola);
  if (texto !== memoria.texto) memoria = { texto, cola };
  return memoria.cola;
}

function escribir(cola: Pendiente[]) {
  guardar(COLA, cola);
  oyentes.forEach((f) => f());
}

export const useCola = () => useSyncExternalStore(suscribirCola, leerCola);

/** Con `enLugarDe`, reemplaza una alta rechazada en su mismo puesto. */
export function encolar(nuevo: Pendiente, enLugarDe?: string) {
  const cola = leerCola();
  if (!enLugarDe) return escribir([...cola, nuevo]);
  const viejo = idLocal(enLugarDe);
  escribir(
    cola.map((p) => {
      if (p.clave === enLugarDe) return nuevo;
      return p.cita.id === viejo ? { ...p, cita: { ...p.cita, id: nuevo.cita.id } } : p;
    }),
  );
}

export function descartar(clave: string) {
  const suyos = idLocal(clave);
  escribir(leerCola().filter((p) => p.clave !== clave && p.cita.id !== suyos));
}

/** La alta ya está en el servidor: lo que colgaba de ella pasa a la cita real. */
export function resolver(clave: string, subida: CitaAgenda) {
  const viejo = idLocal(clave);
  escribir(
    leerCola()
      .filter((p) => p.clave !== clave)
      .map((p) => (p.cita.id === viejo ? { ...p, cita: { ...p.cita, id: subida.id } } : p)),
  );
}

function peticion(p: Pendiente): [string, Opciones] {
  const citas = `/barberias/${p.barberia}/citas`;
  const comun = {
    metodo: 'POST' as 'POST' | 'PUT',
    cabeceras: { 'Idempotency-Key': p.clave },
    espera: 15000,
  };
  if (p.tipo === 'pago') {
    return [`${citas}/${p.cita.id}/pago`, { ...comun, metodo: 'PUT', cuerpo: { medio: p.medio } }];
  }
  if (p.tipo === 'crear') {
    return [citas, { ...comun, cuerpo: { ...p.cuerpo, sin_conexion: true } }];
  }
  const hace = p.tocado ? Math.floor((Date.now() - p.tocado) / 60000) : 0;
  const cuerpo = { estado: p.hacia, estado_visto: p.cita.estado, ...(hace > 0 && { hace_min: hace }) };
  return [`${citas}/${p.cita.id}/estado`, { ...comun, cuerpo }];
}

/** Con estos se vuelve a intentar; con los demás, el servidor ya decidió. */
const PASAJEROS = [
  'sin_conexion',
  'no_disponible',
  'sin_sesion',
  'correo_sin_verificar',
  'demasiadas_peticiones',
  'barberia_suspendida',
];

type Enviar = (ruta: string, opciones: Opciones) => Promise<CitaAgenda>;

async function vaciar(enviar: Enviar) {
  let subidos = 0;
  for (;;) {
    const cola = leerCola();
    // Solo espera lo que cuelga de una alta rechazada: no hay cita a la cual aplicarlo.
    const frenadas = new Set(
      cola.filter((p) => p.rechazo && p.tipo === 'crear').map((p) => p.cita.id),
    );
    const p = cola.find((x) => !x.rechazo && !frenadas.has(x.cita.id));
    if (!p) return subidos;
    let quedo: CitaAgenda;
    try {
      quedo = await enviar(...peticion(p));
    } catch (e) {
      if (!(e instanceof ErrorApi) || PASAJEROS.includes(e.codigo)) return subidos;
      const rechazo = { codigo: e.codigo, campo: e.campo };
      escribir(leerCola().map((x) => (x.clave === p.clave ? { ...x, rechazo } : x)));
      continue;
    }
    subidos += 1;
    ponerEnCopia(p.barberia, quedo);
    if (p.tipo === 'crear') resolver(p.clave, quedo);
    else escribir(leerCola().filter((x) => x.clave !== p.clave));
  }
}

let corriendo: Promise<number> | null = null;

/** Un envío a la vez, también entre pestañas. */
export function sincronizar(enviar: Enviar): Promise<number> {
  const candado = (navigator as Partial<Navigator>).locks;
  corriendo ??= Promise.resolve(
    candado ? candado.request('parce-cola', () => vaciar(enviar)) : vaciar(enviar),
  ).finally(() => (corriendo = null));
  return corriendo;
}

/** Provisional, con el reloj del celular; al subir, el servidor decide. */
function ocupaAlTocar(c: CitaAgenda, tocado: number) {
  const d = new Date(tocado);
  const fecha = [d.getFullYear(), d.getMonth() + 1, d.getDate()]
    .map((n) => String(n).padStart(2, '0'))
    .join('-');
  if (fecha !== c.fecha) return c.duracion_min;
  const toque = Math.floor((d.getHours() * 60 + d.getMinutes()) / 5) * 5;
  return Math.min(c.duracion_min, Math.max(5, toque - minutos(c.hora)));
}

/** Cómo queda la cita con un pendiente aplicado. */
function despues(base: CitaAgenda, p: Pendiente, caja: boolean): Partial<CitaAgenda> {
  if (p.tipo === 'pago') return { medio_pago: p.medio };
  if (p.tipo === 'crear') return {};
  const en_caja = p.hacia === 'completada' && caja;
  const ocupa_min =
    marcada(p.hacia) && p.tocado ? ocupaAlTocar(base, p.tocado) : base.duracion_min;
  return {
    estado: p.hacia,
    en_caja,
    medio_pago: en_caja ? base.medio_pago : undefined,
    ocupa_min,
  };
}

/** El día como se ve con lo que falta por subir. */
export function conPendientes(dia: DiaAgenda, barberia: string, cola: Pendiente[]): DiaAgenda {
  const citas = new Map<string, CitaVista>(dia.citas.map((c) => [c.id, c]));
  let cambio = false;
  for (const p of cola) {
    if (p.barberia !== barberia || p.rechazo) continue;
    const base = p.tipo === 'crear' ? p.cita : citas.get(p.cita.id);
    if (!base || base.fecha !== dia.fecha) continue;
    citas.set(base.id, { ...base, ...despues(base, p, dia.caja), por_subir: true });
    cambio = true;
  }
  if (!cambio) return dia;
  const lista = [...citas.values()].sort((a, b) => a.hora.localeCompare(b.hora));
  const cuantas = (estado: EstadoCita) => lista.filter((c) => c.estado === estado);
  const atendidas = cuantas('completada');
  return {
    ...dia,
    citas: lista,
    resumen: {
      citas: lista.length - cuantas('cancelada').length,
      por_confirmar: cuantas('reservada').length,
      atendidas: atendidas.length,
      ingresos:
        dia.resumen.ingresos == null
          ? dia.resumen.ingresos
          : atendidas.reduce((suma, c) => suma + c.precio, 0),
    },
  };
}
