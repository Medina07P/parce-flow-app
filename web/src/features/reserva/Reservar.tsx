import { CalendarX, CirclePause, SearchX } from 'lucide-react';
import { useCallback, useState, type FormEvent } from 'react';
import { useParams, useSearchParams } from 'react-router';
import { ErrorApi, pedir } from '../../api/cliente';
import type { CitaCreada, HorasLibres, PortadaPublica } from '../../api/tipos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { hora12 } from '../horario/horas';
import { Anuncio } from '../fidelidad/Anuncio';
import { cortesiaEnPalabras } from '../fidelidad/textos';
import { useDatosDeMiCuenta } from '../mi/useDatosDeMiCuenta';
import { DatosLocal } from '../pagina/DatosLocal';
import { usePaleta } from '../pagina/usePaleta';
import { Bloqueo } from './Bloqueo';
import { PasoCuando } from './Cuando';
import { PasoDatos, SIN_DATOS, type DatosCliente } from './Datos';
import { Retrato } from './Retrato';
import { Encabezado } from './Encabezado';
import { Espera } from './Espera';
import { CUALQUIERA, PasoBarbero, PasoServicio } from './Opciones';
import { claveNueva } from '../../api/clave';
import { diaCorto, MAX_SERVICIOS, pesos, totales } from './textos';
import { Tiquete } from './Tiquete';
import { usePublico } from './usePublico';
import { useManifiestoDePagina } from '../../instalar/pagina';

/** La página pública `/b/{slug}`: sin sesión y con el nombre de la barbería, no la marca. */
export function Reservar() {
  const { slug = '' } = useParams();
  // Instalada desde aquí, abre las reservas de esta barbería.
  useManifiestoDePagina();
  const ruta = `/publico/barberias/${encodeURIComponent(slug)}`;
  const [portada, recargar] = usePublico<PortadaPublica>(ruta);
  const datos = portada.estado === 'listo' ? portada.datos : null;
  usePaleta(datos?.paleta, datos?.fondo);
  // Con la cita hecha, o con el cupo lleno, ya no se ve la portada.
  const [terminado, setTerminado] = useState(false);

  return (
    <>
      {/* Mientras se ve la portada, el logo y el nombre van sobre ella: no se repiten. */}
      <Encabezado
        nombre={datos && (!datos.portada || terminado) ? datos.nombre : ''}
        logo={datos?.logo} fondo={datos?.fondo}
      />
      <main className="mx-auto max-w-md px-4">
        {portada.estado === 'cargando' ? (
          <Cargando />
        ) : portada.estado === 'listo' ? (
          <Recorrido slug={slug} ruta={ruta} portada={portada.datos} alTerminar={setTerminado} />
        ) : portada.codigo === 'no_encontrada' ? (
          <Bloqueo
            Icono={SearchX}
            titulo="No encontramos esa barbería"
            texto="Revisa el enlace o pídeselo de nuevo a la barbería."
          />
        ) : (
          <AvisoError codigo={portada.codigo} reintentar={recargar} />
        )}
      </main>
    </>
  );
}

interface Eleccion {
  /** En el orden en que se marcaron. */
  servicios: string[];
  barbero: string | null;
  dia: string | null;
  hora: string | null;
}

const SIN_ELEGIR: Eleccion = { servicios: [], barbero: null, dia: null, hora: null };

function Recorrido({
  slug,
  ruta,
  portada,
  alTerminar,
}: {
  slug: string;
  ruta: string;
  portada: PortadaPublica;
  alTerminar: (terminado: boolean) => void;
}) {
  // Quien llega desde la página de un barbero ya lo trae elegido.
  const [parametros, setParametros] = useSearchParams();
  const fijo = portada.barberos.find(
    (b) => b.identificador === parametros.get('barbero') && b.servicios.length > 0,
  );
  const servicios = fijo
    ? portada.servicios.filter((s) => fijo.servicios.includes(s.id))
    : portada.servicios;
  // «Reservar de nuevo» llega con los de la última visita: se marcan los que sigan.
  const [eleccion, setEleccion] = useState(() => ({
    ...SIN_ELEGIR,
    barbero: fijo?.id ?? null,
    servicios: (parametros.get('servicios')?.split(',') ?? [])
      .filter((id) => servicios.some((s) => s.id === id))
      .slice(0, MAX_SERVICIOS),
  }));
  // Mientras se marcan servicios, los pasos que aparecen no mueven la pantalla.
  const [salta, setSalta] = useState(false);
  const [datos, setDatos] = useState<DatosCliente>(SIN_DATOS);
  useDatosDeMiCuenta(setDatos);
  const [clave, setClave] = useState(claveNueva);
  const [comprobante, setComprobante] = useState('');
  const [intento, setIntento] = useState(0);
  const [enviando, setEnviando] = useState(false);
  const [error, setError] = useState<ErrorApi | null>(null);
  const [aviso, setAviso] = useState('');
  const [cita, setCita] = useState<CitaCreada | null>(null);
  const [lleno, setLleno] = useState(false);
  const [cerrada, setCerrada] = useState(!portada.recibe_reservas);

  const { barbero, dia, hora } = eleccion;
  const marcados = eleccion.servicios
    .map((id) => servicios.find((s) => s.id === id))
    .filter((s) => s !== undefined);
  const haySer = marcados.length > 0;
  const consulta =
    haySer && barbero && dia
      ? new URLSearchParams({
          servicios: eleccion.servicios.join(','),
          ...(barbero === CUALQUIERA ? {} : { barbero }),
          fecha: dia,
        })
      : null;
  const [horas, recargarHoras] = usePublico<HorasLibres>(
    consulta && `${ruta}/disponibilidad?${consulta}`,
  );
  const alTener = useCallback((nuevo: string) => setComprobante(nuevo), []);

  const total = totales(marcados);
  const hacen = (b: PortadaPublica['barberos'][number], ids: string[]) =>
    ids.every((id) => b.servicios.includes(id));
  const capaces = portada.barberos.filter((b) => haySer && hacen(b, eleccion.servicios));

  function elegir(cambio: Partial<Eleccion>) {
    setEleccion((e) => ({ ...e, ...cambio }));
    // Otra hora es otra cita: no puede reutilizar la clave de un envío anterior.
    setClave(claveNueva());
    setAviso('');
    setError(null);
  }

  function marcarServicio(id: string) {
    const nuevos = eleccion.servicios.includes(id)
      ? eleccion.servicios.filter((s) => s !== id)
      : [...eleccion.servicios, id];
    // «Cualquiera» sigue si queda alguien; un barbero, si hace todos.
    const sigue = portada.barberos.some(
      (b) => (barbero === CUALQUIERA || b.id === barbero) && hacen(b, nuevos),
    );
    setSalta(false);
    elegir({
      servicios: nuevos,
      barbero: sigue ? barbero : null,
      hora: null,
    });
  }

  async function reservar(evento: FormEvent) {
    evento.preventDefault();
    if (!hora || enviando) return;
    setAviso('');
    if (!datos.autoriza) return setError(new ErrorApi('dato_no_valido', 'autorizacion'));
    if (!comprobante) return setError(new ErrorApi('sin_verificar'));
    setError(null);
    setEnviando(true);
    try {
      const creada = await pedir<CitaCreada>(`${ruta}/citas`, null, {
        metodo: 'POST',
        cabeceras: { 'Idempotency-Key': clave },
        cuerpo: {
          servicios: eleccion.servicios,
          barbero: barbero === CUALQUIERA ? null : barbero,
          fecha: dia,
          hora,
          ...datos,
          turnstile: comprobante,
        },
      });
      setCita(creada);
      alTerminar(true);
      window.scrollTo?.(0, 0);
    } catch (fallo) {
      const problema = fallo instanceof ErrorApi ? fallo : new ErrorApi('sin_conexion');
      // El comprobante ya se gastó.
      setComprobante('');
      setIntento((n) => n + 1);
      if (problema.codigo === 'franja_ocupada' || problema.codigo === 'fuera_de_horario') {
        elegir({ hora: null });
        setAviso(
          problema.codigo === 'franja_ocupada'
            ? `Alguien acaba de tomar las ${hora12(hora)} Tus datos siguen aquí: elige otra hora.`
            : 'Esa hora ya no está disponible. Elige otra.',
        );
        recargarHoras();
      } else if (problema.codigo === 'limite_de_citas') {
        setLleno(true);
        alTerminar(true);
      } else if (problema.codigo === 'no_recibe_reservas') {
        setCerrada(true);
      } else {
        setError(problema);
      }
    } finally {
      setEnviando(false);
    }
  }

  if (cerrada) {
    return (
      <Bloqueo
        Icono={CirclePause}
        titulo="No está recibiendo reservas"
        texto={`${portada.nombre} no está agendando por aquí en este momento.`}
      />
    );
  }
  if (lleno) {
    return (
      <Bloqueo
        Icono={CalendarX}
        titulo="Ya tienes 3 citas"
        texto="Para agendar otra o cambiar alguna, escríbele a la barbería."
        whatsapp={portada.whatsapp}
      />
    );
  }
  if (cita) {
    return (
      <Tiquete
        cita={cita}
        barberia={portada.nombre}
        whatsapp={portada.whatsapp}
        moneda={portada.moneda}
        premios={!!portada.fidelidad}
        aNombreDe={`${datos.nombre.trim()} ${datos.apellido.trim()}`}
        otra={() => {
          setCita(null);
          alTerminar(false);
          elegir({ ...SIN_ELEGIR, barbero: fijo?.id ?? null });
        }}
      />
    );
  }

  return (
    <form noValidate className="space-y-5" onSubmit={(e) => void reservar(e)}>
      {portada.fidelidad && <Anuncio {...portada.fidelidad} />}
      <DatosLocal barberia={portada} />
      {fijo && (
        <p className="flex min-h-14 items-center gap-3 rounded-2xl border-2 border-texto bg-superficie px-3.5 py-2">
          <Retrato barbero={fijo} />
          <span className="min-w-0 flex-1">
            Reservas con <b>{fijo.nombre}</b>
          </span>
          <button
            type="button"
            className="min-h-11 font-bold text-acento"
            onClick={() => {
              setParametros({}, { replace: true });
              elegir({ barbero: null, hora: null });
            }}
          >
            Cambiar
          </button>
        </p>
      )}
      <PasoServicio
        servicios={servicios}
        moneda={portada.moneda}
        elegidos={eleccion.servicios}
        marcar={marcarServicio}
      />
      {haySer && (
        <PasoBarbero
          slug={slug}
          salta={salta}
          sinNadie={
            marcados.length > 1
              ? 'Ningún barbero hace esos servicios juntos. Resérvalos por separado.'
              : undefined
          }
          barberos={capaces}
          elegido={barbero}
          elegir={(id) => {
            setSalta(true);
            elegir({ barbero: id, hora: null });
          }}
        />
      )}
      {haySer && barbero && (
        <PasoCuando
          salta={salta}
          hoy={portada.hoy}
          dia={dia}
          elegirDia={(fecha) => elegir({ dia: fecha, hora: null })}
          horas={horas}
          recargar={recargarHoras}
          hora={hora}
          elegirHora={(h) => elegir({ hora: h })}
          aviso={aviso}
          espera={
            dia && (
              <Espera
                key={consulta?.toString()}
                ruta={ruta}
                barberia={portada.nombre}
                pedido={{
                  servicios: eleccion.servicios,
                  barbero: barbero === CUALQUIERA ? null : barbero,
                  fecha: dia,
                }}
                inicial={{
                  nombre: `${datos.nombre} ${datos.apellido}`.trim(),
                  celular: datos.celular,
                }}
                hayCupo={recargarHoras}
              />
            )
          }
        />
      )}
      {hora && (
        <PasoDatos
          barberia={portada.nombre}
          datos={datos}
          cambiar={(cambio) => {
            setDatos((d) => ({ ...d, ...cambio }));
            setError(null);
          }}
          campo={error?.campo}
          intento={intento}
          alTener={alTener}
          ofreceVolver={portada.volver}
          cortesia={portada.cumple ? cortesiaEnPalabras(portada.cumple) : undefined}
        />
      )}
      <Mensaje error={error} />
      {haySer && (
        <div className="sticky bottom-0 -mx-4 border-t-2 border-texto bg-superficie px-4 py-3">
          <p className="flex justify-between gap-3 font-bold">
            <span>
              {marcados.map((s) => s.nombre).join(' + ')}
              {dia && hora && (
                <span className="block text-sm font-normal whitespace-nowrap">
                  {diaCorto(dia)}, {hora12(hora)}
                </span>
              )}
            </span>
            <span className="font-titulo font-extrabold whitespace-nowrap">
              {marcados.length > 1 && `${total.duracion_min} min · `}
              {pesos(total.precio, portada.moneda)}
            </span>
          </p>
          {hora && (
            <button type="submit" className="boton-principal mt-2 w-full" disabled={enviando}>
              Confirmar reserva
            </button>
          )}
        </div>
      )}
    </form>
  );
}
