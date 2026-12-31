import { ArrowLeft } from 'lucide-react';
import { useEffect, useState } from 'react';
import { ErrorApi, pedir } from '../../api/cliente';
import type { CambioHoraPeticion, EnlaceDeCita, HorasLibres, PortadaPublica } from '../../api/tipos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hoja } from '../../componentes/Hoja';
import { hora12 } from '../horario/horas';
import { PasoCuando } from '../reserva/Cuando';
import { CUALQUIERA, PasoBarbero } from '../reserva/Opciones';
import { diaCorto, fechaLarga } from '../reserva/textos';
import { usePublico } from '../reserva/usePublico';

const TOMADA = 'Esa hora ya no está disponible. Tu cita sigue como estaba: elige otra.';
const NO_SE_PUDO = 'No se pudo guardar. Intenta de nuevo en un momento.';

/** Elegir barbero, día y hora nuevos. El servicio y el precio quedan como estaban. */
export function CambiarHora({
  codigo,
  cita,
  hecha,
  cambio,
  cerrar,
}: {
  codigo: string;
  cita: EnlaceDeCita;
  hecha: (cita: EnlaceDeCita) => void;
  /** La cita ya no está como se vio: hay que volver a leerla. */
  cambio: (causa: string) => void;
  cerrar: () => void;
}) {
  const [portada, recargar] = usePublico<PortadaPublica>(
    `/publico/barberias/${encodeURIComponent(cita.slug)}`,
  );
  const [eleccion, setEleccion] = useState<{
    barbero: string | null;
    dia: string | null;
    hora: string | null;
  }>({ barbero: null, dia: null, hora: null });
  const [preguntando, setPreguntando] = useState(false);
  const [enviando, setEnviando] = useState(false);
  const [aviso, setAviso] = useState('');
  // Se llega desde un botón de abajo: la pantalla nueva empieza arriba.
  // Con llaves: `scrollTo` puede devolver una promesa, y React la tomaría por la limpieza.
  useEffect(() => {
    window.scrollTo?.(0, 0);
  }, []);
  const { barbero, dia, hora } = eleccion;
  const consulta =
    barbero && dia
      ? new URLSearchParams({
          ...(barbero === CUALQUIERA ? {} : { barbero }),
          fecha: dia,
        })
      : null;
  const [horas, recargarHoras] = usePublico<HorasLibres>(
    consulta && `/publico/cita/disponibilidad?${consulta}`,
    codigo,
  );

  if (portada.estado === 'cargando') return <Cargando />;
  if (portada.estado === 'error') {
    return <AvisoError codigo={portada.codigo} reintentar={recargar} />;
  }
  const capaces = portada.datos.barberos.filter((b) =>
    cita.servicios.every((id) => b.servicios.includes(id)),
  );
  const nuevo = capaces.find((b) => b.id === barbero)?.nombre ?? 'quien esté libre';

  async function guardar() {
    if (!dia || !hora) return;
    setPreguntando(false);
    setEnviando(true);
    setAviso('');
    const cuerpo: CambioHoraPeticion = {
      barbero: barbero === CUALQUIERA ? null : barbero,
      fecha: dia,
      hora,
      visto: { barbero: cita.barbero_id, fecha: cita.fecha, hora: cita.hora },
    };
    try {
      hecha(
        await pedir<EnlaceDeCita>('/publico/cita/horario', null, {
          metodo: 'PUT',
          cabeceras: { 'X-Codigo-Cita': codigo },
          cuerpo,
        }),
      );
    } catch (fallo) {
      const causa = fallo instanceof ErrorApi ? fallo.codigo : '';
      if (causa === 'franja_ocupada' || causa === 'fuera_de_horario') {
        setEleccion((e) => ({ ...e, hora: null }));
        setAviso(TOMADA);
        recargarHoras();
      } else if (['cita_cambio', 'plazo_vencido', 'no_recibe_reservas'].includes(causa)) {
        cambio(causa);
      } else {
        setAviso(NO_SE_PUDO);
      }
    } finally {
      setEnviando(false);
    }
  }

  return (
    <div className="space-y-5">
      <button type="button" className="boton" onClick={cerrar}>
        <ArrowLeft aria-hidden size={18} />
        Dejar mi cita como está
      </button>
      <h1 className="text-3xl">Cambiar hora</h1>
      <p className="text-suave">
        Ahora: {fechaLarga(cita.fecha).toLowerCase()}, {hora12(cita.hora)} con {cita.barbero}
      </p>
      <PasoBarbero
        numero={1}
        sinNadie={
          cita.servicios.length > 1
            ? 'Por ahora nadie hace esos servicios juntos. Escríbele a la barbería.'
            : 'Por ahora nadie ofrece este servicio. Escríbele a la barbería.'
        }
        slug={cita.slug}
        barberos={capaces}
        elegido={barbero}
        elegir={(id) => setEleccion((e) => ({ ...e, barbero: id, hora: null }))}
      />
      {barbero && (
        <PasoCuando
          numero={2}
          hoy={cita.hoy}
          dia={dia}
          elegirDia={(fecha) => setEleccion((e) => ({ ...e, dia: fecha, hora: null }))}
          horas={horas}
          recargar={recargarHoras}
          hora={hora}
          elegirHora={(h) => {
            setEleccion((e) => ({ ...e, hora: h }));
            setAviso('');
          }}
          aviso={aviso}
        />
      )}
      {dia && hora && (
        <div className="sticky bottom-0 -mx-4 border-t-2 border-texto bg-superficie px-4 py-3">
          <p className="font-bold">
            {diaCorto(dia)}, {hora12(hora)}
          </p>
          <button
            type="button"
            className="boton-principal mt-2 w-full"
            disabled={enviando}
            onClick={() => setPreguntando(true)}
          >
            Revisar el cambio
          </button>
        </div>
      )}
      {preguntando && dia && hora && (
        <Hoja titulo="¿Cambiar la hora?" cerrar={() => setPreguntando(false)}>
          <h2 className="text-xl">¿Cambiar la hora?</h2>
          <dl className="space-y-2">
            <div>
              <dt className="text-sm text-suave">Antes</dt>
              <dd className="line-through">
                {fechaLarga(cita.fecha)}, {hora12(cita.hora)} con {cita.barbero}
              </dd>
            </div>
            <div>
              <dt className="text-sm text-suave">Después</dt>
              <dd className="font-bold">
                {fechaLarga(dia)}, {hora12(hora)} con {nuevo}
              </dd>
            </div>
          </dl>
          <button type="button" className="boton-principal w-full" onClick={() => void guardar()}>
            Sí, cambiar la hora
          </button>
          <button
            type="button"
            data-foco
            className="boton w-full"
            onClick={() => setPreguntando(false)}
          >
            No, seguir mirando
          </button>
        </Hoja>
      )}
    </div>
  );
}
