import { ChevronLeft, ChevronRight, Plus } from 'lucide-react';
import { useCallback, useEffect, useState } from 'react';
import { Link, useLocation, useSearchParams } from 'react-router';
import type { Barbero, CitaAgenda, DiaAgenda, PanelBarberia, Servicio } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { CopiarEnlace } from '../../componentes/CopiarEnlace';
import { AvisoError, Cargando, useConectado } from '../../componentes/Estados';
import { Insignia } from '../../componentes/Insignia';
import { Mensaje } from '../../componentes/Mensaje';
import { Tostada } from '../../componentes/Tostada';
import { conPendientes, esLocal, useCola } from '../../sinConexion/cola';
import { PorSubir } from '../../sinConexion/PorSubir';
import { COLA_SUBIDA, useGuardarSemana } from '../../sinConexion/useSincronizar';
import { useAnotarPago } from '../caja/useAnotarPago';
import { NotaDeCita } from '../clientes/NotaDeCita';
import { ConBarberia } from '../panel/ConBarberia';
import { InicioPanel } from '../panel/Panel';
import { pesos } from '../reserva/textos';
import { AvisarCambio } from './AvisarCambio';
import { Columna, Punto } from './Columna';
import { CorteDeCliente } from './CorteDeCliente';
import { EnEspera } from './EnEspera';
import { PremioDeCita } from '../fidelidad/PremioDeCita';
import { useGanoPremio } from '../fidelidad/useGanoPremio';
import { HojaCita } from './HojaCita';
import { mensajeCambio, mensajePremio } from './mensajes';
import { Semana } from './Semana';
import { SinSenal } from './SinSenal';
import { minutos, otroDia, textoHora, tituloDia } from './textos';
import { useCambiarCita } from './useCambiarCita';
import { useSenal } from './useSenal';

export function Agenda() {
  return (
    <ConBarberia>
      {(barberia) =>
        barberia.rol === 'dueno' ? <DelDueno barberia={barberia} /> : <Dia barberia={barberia} />
      }
    </ConBarberia>
  );
}

/** Mientras falte algo para poder reservar, al dueño se le muestran los pasos. */
function DelDueno({ barberia }: { barberia: PanelBarberia }) {
  const [servicios, repetirServicios] = useRecurso<Servicio[]>(
    `/barberias/${barberia.id}/servicios`,
  );
  const [barberos, repetirBarberos] = useRecurso<Barbero[]>(`/barberias/${barberia.id}/barberos`);
  if (servicios.estado === 'error') {
    return <AvisoError codigo={servicios.codigo} reintentar={repetirServicios} />;
  }
  if (barberos.estado === 'error') {
    return <AvisoError codigo={barberos.codigo} reintentar={repetirBarberos} />;
  }
  if (servicios.estado === 'cargando' || barberos.estado === 'cargando') return <Cargando />;
  const activos = barberos.datos.filter((b) => b.activo);
  const lista =
    servicios.datos.some((s) => s.activo) &&
    activos.length > 0 &&
    activos.every((b) => b.horario.length > 0);
  return lista ? <Dia barberia={barberia} /> : <InicioPanel barberia={barberia} />;
}

interface Abierta {
  id: string;
  cancelando: boolean;
}

/** Lo que deja el formulario al volver. */
export interface Llegada {
  aviso?: string;
  barbero: string;
  /** La cita que se quiere ver, si se llega desde la ficha de un cliente. */
  cita?: string;
  /** La cita reprogramada, si llegó con celular para avisarle. */
  movida?: CitaAgenda;
}

const cuantas = (n: number, uno: string) => `${n} ${uno}${n === 1 ? '' : 's'}`;

function Dia({ barberia }: { barberia: PanelBarberia }) {
  const [busqueda, setBusqueda] = useSearchParams();
  const pedida = busqueda.get('fecha');
  const [dia, reintentar, recargar] = useRecurso<DiaAgenda>(
    `/barberias/${barberia.id}/agenda${pedida ? `?fecha=${pedida}` : ''}`,
  );
  const { cambiar, enviando, error, olvidar } = useCambiarCita(barberia.id);
  const pago = useAnotarPago(barberia.id);
  // Lo que se acaba de guardar en otra pantalla se avisa aquí, en la columna de su barbero.
  const llegada = useLocation().state as Llegada | null;
  const [abierta, setAbierta] = useState<Abierta | null>(
    llegada?.cita ? { id: llegada.cita, cancelando: false } : null,
  );
  const [elegido, setElegido] = useState(llegada?.barbero);
  const [movida, setMovida] = useState(llegada?.movida);
  const [aviso, setAviso] = useState(llegada?.aviso ?? '');
  const quitarAviso = useCallback(() => setAviso(''), []);
  const sinSenal = useSenal(barberia.id, recargar);
  const cola = useCola();
  const ganoPremio = useGanoPremio(barberia.id);
  useGuardarSemana(barberia.id);
  const conectado = useConectado();
  useEffect(() => {
    window.addEventListener(COLA_SUBIDA, recargar);
    return () => window.removeEventListener(COLA_SUBIDA, recargar);
  }, [recargar]);

  if (dia.estado === 'error') {
    return (
      <div className="space-y-3">
        <AvisoError codigo={dia.codigo} reintentar={reintentar} />
        {/* Sin señal puede no haber copia de ese día: que no quede atrapado en él. */}
        {pedida && (
          <button type="button" className="boton w-full" onClick={() => setBusqueda({})}>
            Volver a hoy
          </button>
        )}
      </div>
    );
  }
  if (dia.estado === 'cargando') return <Cargando />;
  const datos = conPendientes(dia.datos, barberia.id, cola);
  // Mientras llega otro día siguen en la mano los datos del anterior.
  const fecha = pedida ?? datos.hoy;
  const llegando = datos.fecha !== fecha;
  const ir = (nueva: string) => {
    olvidar();
    setBusqueda(nueva === datos.hoy ? {} : { fecha: nueva }, { replace: true });
  };

  const { barberos } = datos;
  const { agendar } = datos.permisos;
  const nueva = `/b/${barberia.slug}/citas/nueva?fecha=${fecha < datos.hoy ? datos.hoy : fecha}`;
  // Desde un hueco: hoy, desde la hora actual; en días pasados no se agenda.
  const desdeHueco =
    !agendar || datos.fecha < datos.hoy
      ? undefined
      : datos.fecha === datos.hoy
        ? Math.floor(minutos(datos.ahora) / 5) * 5
        : 0;
  const activo = barberos.find((b) => b.id === elegido) ?? barberos[0];
  const porAvisar = movida && mensajeCambio(movida, barberia.nombre, datos.hoy);
  const cita = abierta && datos.citas.find((c) => c.id === abierta.id);
  const cerrar = () => {
    olvidar();
    pago.olvidar();
    setAbierta(null);
  };
  const abrir = ({ id }: CitaAgenda) => {
    olvidar();
    pago.olvidar();
    setAbierta({ id, cancelando: false });
    // La hora de la barbería decide qué se puede marcar: se pone al día al abrir.
    recargar();
  };

  return (
    <section data-agenda data-ancha={barberos.length > 1 || undefined} className="space-y-4">
      {barberia.estado !== 'al_dia' && <Insignia estado={barberia.estado} />}
      {sinSenal && conectado && <SinSenal actualizar={reintentar} />}
      <PorSubir barberia={barberia.id} slug={barberia.slug} />
      <div className="max-w-md space-y-3">
        <div className="flex items-center gap-2">
          <button
            type="button"
            aria-label="Día anterior"
            className="boton w-12 shrink-0 rounded-full px-0"
            onClick={() => ir(otroDia(fecha, -1))}
          >
            <ChevronLeft aria-hidden />
          </button>
          <h1 className="min-w-0 flex-1 text-center text-2xl">{tituloDia(fecha, datos.hoy)}</h1>
          <button
            type="button"
            aria-label="Día siguiente"
            className="boton w-12 shrink-0 rounded-full px-0"
            onClick={() => ir(otroDia(fecha, 1))}
          >
            <ChevronRight aria-hidden />
          </button>
        </div>
        {fecha !== datos.hoy && (
          <button type="button" className="boton w-full" onClick={() => ir(datos.hoy)}>
            Volver a hoy
          </button>
        )}
        <Semana fecha={fecha} ir={ir} />
        {!llegando && (
          <p className="text-sm font-bold text-suave">
            {`${cuantas(datos.resumen.citas, 'cita')} · ${datos.resumen.por_confirmar} por confirmar${
              datos.fecha !== datos.hoy && datos.resumen.ingresos != null
                ? ` · ${pesos(datos.resumen.ingresos, barberia.moneda)} en ingresos`
                : ''
            }`}
          </p>
        )}
      </div>
      {/* Un error con la hoja abierta se dice dentro de ella. */}
      {!cita && <Mensaje error={error} />}
      {llegando ? (
        <Cargando />
      ) : datos.citas.length === 0 ? (
        <div className="max-w-md space-y-3 pt-4 text-center">
          <h2 className="text-xl">Sin citas este día</h2>
          <p className="text-suave">Las reservas que lleguen aparecen aquí solas.</p>
          <CopiarEnlace texto="Copiar enlace de reservas" ruta={`/b/${barberia.slug}`} />
        </div>
      ) : (
        <>
          {barberos.length > 1 && (
            <div
              role="group"
              aria-label="Barbero"
              className="flex gap-2 overflow-x-auto p-1 min-[900px]:hidden"
            >
              {barberos.map((b) => (
                <button
                  key={b.id}
                  type="button"
                  aria-pressed={b.id === activo?.id}
                  onClick={() => setElegido(b.id)}
                  className="flex min-h-11 shrink-0 cursor-pointer items-center gap-2 rounded-full border-2 border-borde bg-superficie px-4 aria-pressed:border-texto aria-pressed:font-bold"
                >
                  <Punto color={b.color} />
                  <span className="max-w-40 truncate">{b.nombre}</span>
                </button>
              ))}
            </div>
          )}
          <div
            className={
              barberos.length > 1
                ? 'min-[900px]:grid min-[900px]:grid-cols-[repeat(auto-fit,minmax(17rem,1fr))] min-[900px]:items-start min-[900px]:gap-4'
                : ''
            }
          >
            {barberos.map((b) => (
              <div
                key={b.id}
                className={`min-w-0 ${b.id === activo?.id ? '' : 'hidden min-[900px]:block'}`}
              >
                {barberos.length > 1 && (
                  <h2 className="mb-2 hidden items-center gap-2 text-xl min-[900px]:flex">
                    <Punto color={b.color} />
                    {b.nombre}
                  </h2>
                )}
                <Columna
                  barbero={b}
                  citas={datos.citas.filter((c) => c.barbero_id === b.id)}
                  ahora={datos.fecha === datos.hoy ? datos.ahora : undefined}
                  reloj={datos}
                  abrir={abrir}
                  moneda={barberia.moneda}
                  barberia={barberia.nombre}
                  agendar={
                    desdeHueco === undefined
                      ? undefined
                      : {
                          desde: desdeHueco,
                          a: (inicio) => `${nueva}&barbero=${b.id}&hora=${textoHora(inicio)}`,
                        }
                  }
                />
              </div>
            ))}
          </div>
        </>
      )}
      {!llegando && (
        <EnEspera barberia={barberia} fecha={datos.fecha} version={dia.datos} avisar={setAviso} />
      )}
      {cita && (
        <HojaCita
          cita={cita}
          dia={datos}
          barbero={barberos.find((b) => b.id === cita.barbero_id)?.nombre ?? ''}
          moneda={barberia.moneda}
          barberia={barberia.nombre}
          reprogramar={
            agendar ? `/b/${barberia.slug}/citas/${cita.id}?fecha=${cita.fecha}` : undefined
          }
          cancelando={abierta.cancelando}
          gustos={
            esLocal(cita.id) ? undefined : (
              <NotaDeCita key={cita.id} barberia={barberia.id} cita={cita.id} nombre={cita.nombre} />
            )
          }
          corte={
            esLocal(cita.id) ? undefined : (
              <CorteDeCliente key={`corte-${cita.id}`} barberia={barberia.id} cita={cita.id} />
            )
          }
          premio={
            esLocal(cita.id) ? undefined : (
              <PremioDeCita
                key={`premio-${cita.id}-${cita.estado}-${cita.precio}`}
                barberia={barberia.id}
                cita={cita.id}
                moneda={barberia.moneda}
                cambiada={recargar}
                avisar={(p) => mensajePremio(cita, barberia.nombre, p)}
              />
            )
          }
          enviando={enviando || pago.enviando}
          error={error ?? pago.error}
          cerrar={cerrar}
          pagar={(medio) =>
            void pago.anotar(cita, medio).then(async (hecho) => {
              if (!hecho) return;
              // Si completó la tarjeta, la hoja se queda para avisarle.
              if (!(await ganoPremio(cita.id))) setAbierta(null);
              setAviso(hecho);
              recargar();
            })
          }
          pedirCancelar={() => {
            olvidar();
            setAbierta({ id: cita.id, cancelando: true });
          }}
          cambiar={(hacia) =>
            void cambiar(cita, hacia, (fallo) => {
              // Otro la cambió primero: se cierra, se dice y se muestra cómo quedó.
              if (fallo.codigo !== 'cita_cambio') return;
              setAbierta(null);
              recargar();
            }).then(async (hecho) => {
              if (!hecho) return;
              // Queda abierta para anotar el pago o para avisar del premio.
              const cobra = hacia === 'completada' && datos.caja && cita.precio > 0;
              const gano = hacia === 'completada' && (await ganoPremio(cita.id));
              if (!cobra && !gano) setAbierta(null);
              setAviso(hecho);
              recargar();
            })
          }
        />
      )}
      {agendar && (
        <>
          {/* Deja libre lo que tapa el botón al llegar al final. */}
          <div aria-hidden="true" className="h-16" />
          <div
            data-flotante
            className="pointer-events-none fixed inset-x-0 bottom-[calc(4.75rem+env(safe-area-inset-bottom))] z-10"
          >
            <div
              className={`mx-auto flex justify-end px-4 ${barberos.length > 1 ? 'max-w-md min-[900px]:max-w-6xl' : 'max-w-md'}`}
            >
              <Link
                to={nueva}
                aria-label="Nueva cita"
                className="pointer-events-auto grid size-15 place-items-center rounded-[1.25rem] bg-relleno text-sobre-relleno shadow-[0_6px_18px_rgb(9_13_28/0.28)]"
              >
                <Plus aria-hidden size={28} />
              </Link>
            </div>
          </div>
        </>
      )}
      {porAvisar && (
        <AvisarCambio nombre={movida.nombre} {...porAvisar} cerrar={() => setMovida(undefined)} />
      )}
      <Tostada aviso={aviso} quitar={quitarAviso} />
    </section>
  );
}
