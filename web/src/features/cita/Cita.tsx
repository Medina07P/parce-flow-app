import { CalendarClock, Check, CircleX, Clock, SearchX } from 'lucide-react';
import { useCallback, useState } from 'react';
import { Link, useLocation } from 'react-router';
import { ErrorApi, pedir } from '../../api/cliente';
import { enlaceCita } from '../../api/enlace';
import type { EnlaceDeCita } from '../../api/tipos';
import { enlaceWhatsapp } from '../../api/whatsapp';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Estrellas } from '../../componentes/Estrellas';
import { Hoja } from '../../componentes/Hoja';
import { Tostada } from '../../componentes/Tostada';
import { hora12 } from '../horario/horas';
import { MiTarjeta } from '../fidelidad/MiTarjeta';
import { BotonGuardar } from '../mi/BotonGuardar';
import { ComoLlegar } from '../pagina/DatosLocal';
import { usePaleta } from '../pagina/usePaleta';
import { useManifiestoDePagina } from '../../instalar/pagina';
import { BotonInstalar } from '../../instalar/BotonInstalar';
import { Bloqueo } from '../reserva/Bloqueo';
import { Boleto, BotonCalendario } from '../reserva/Boleto';
import { Encabezado } from '../reserva/Encabezado';
import { fechaLarga, pesos } from '../reserva/textos';
import { usePublico } from '../reserva/usePublico';
import { AvisarCita } from './AvisarCita';
import { RecordarVolver } from './RecordarVolver';
import { CambiarHora } from './CambiarHora';
import { Calificar } from './Calificar';

const AVISOS: Record<string, string> = {
  cita_cambio: 'La cita cambió. Revisa los datos y vuelve a intentarlo.',
  plazo_vencido: 'Ya pasó el plazo para cambiar o cancelar por aquí.',
  no_recibe_reservas: 'La barbería no está agendando por aquí en este momento.',
};
const NO_SE_PUDO = 'No se pudo guardar. Intenta de nuevo en un momento.';
const HECHO = { asistencia: 'Asistencia confirmada', cancelacion: 'Cita cancelada' };

/** `/c#codigo`: la cita de quien tiene el enlace. Abrirla no cambia nada. */
export function Cita() {
  const codigo = useLocation().hash.slice(1);
  useManifiestoDePagina();
  const [vista, recargar] = usePublico<EnlaceDeCita>(
    /^[\w-]+$/.test(codigo) ? '/publico/cita' : null,
    codigo,
  );
  const [aviso, setAviso] = useState('');
  // Un enlace cortado («abc…») no viaja en una cabecera: es un enlace malo, no falta de red.
  const perdida =
    !/^[\w-]+$/.test(codigo) || (vista.estado === 'error' && vista.codigo === 'cita_no_encontrada');

  const datos = vista.estado === 'listo' ? vista.datos : null;
  usePaleta(datos?.paleta, datos?.fondo);

  return (
    <>
      <Encabezado nombre={datos?.barberia ?? ''} logo={datos?.logo} fondo={datos?.fondo} />
      <main className="mx-auto max-w-md px-4">
        {perdida ? (
          <Bloqueo
            Icono={SearchX}
            titulo="No encontramos esa cita"
            texto="Revisa que el enlace esté completo o escríbele a la barbería."
          />
        ) : vista.estado === 'cargando' ? (
          <Cargando />
        ) : vista.estado === 'error' ? (
          <AvisoError codigo={vista.codigo} reintentar={recargar} />
        ) : (
          <Vista
            codigo={codigo}
            inicial={vista.datos}
            aviso={aviso}
            avisar={setAviso}
            recargar={recargar}
          />
        )}
      </main>
    </>
  );
}

/** «a la 1:00 p. m.», «a las 3:00 p. m.». `hora12` ya termina en punto. */
const aLas = (hora: string) => `${/^(01|13):/.test(hora) ? 'a la' : 'a las'} ${hora12(hora)}`;

function estadoDe(c: EnlaceDeCita) {
  if (c.estado === 'cancelada')
    return {
      titulo: c.cancelada_por === 'cliente' ? 'Cancelaste tu cita' : 'La barbería canceló tu cita',
      texto: 'Cancelada',
      Icono: CircleX,
      color: 'text-suave',
    };
  if (c.pasada || c.estado === 'completada' || c.estado === 'no_asistio')
    return { titulo: 'Tu cita ya pasó', texto: 'Ya pasó', Icono: Clock, color: 'text-suave' };
  if (c.estado === 'reservada')
    return { titulo: 'Tu cita', texto: 'Pendiente', Icono: Clock, color: 'insignia-aviso' };
  return { titulo: 'Tu cita', texto: 'Confirmada', Icono: Check, color: 'text-bien' };
}

function Marca({ texto, Icono, color }: { texto: string; Icono: typeof Check; color: string }) {
  return (
    <span
      className={`inline-flex items-center gap-1 rounded-full border-2 border-current px-3 py-0.5 text-sm font-bold ${color}`}
    >
      <Icono aria-hidden size={14} />
      {texto}
    </span>
  );
}

function Vista({
  codigo,
  inicial,
  aviso,
  avisar,
  recargar,
}: {
  codigo: string;
  inicial: EnlaceDeCita;
  aviso: string;
  avisar: (texto: string) => void;
  recargar: () => void;
}) {
  const [cita, setCita] = useState(inicial);
  const [enviando, setEnviando] = useState(false);
  const [preguntando, setPreguntando] = useState(false);
  const [cambiando, setCambiando] = useState(false);
  const [hecho, setHecho] = useState('');
  const quitarHecho = useCallback(() => setHecho(''), []);
  const estado = estadoDe(cita);
  const { texto, Icono, color } = estado;
  const titulo =
    cita.calificable === 'disponible'
      ? '¿Cómo te fue?'
      : cita.calificable === 'hecha'
        ? `Gracias, ${cita.nombre}`
        : estado.titulo;
  const abierta = !cita.pasada && (cita.estado === 'reservada' || cita.estado === 'confirmada');
  const dia = fechaLarga(cita.fecha).toLowerCase();
  const hasta =
    cita.cancelar_hasta_fecha === cita.hoy
      ? 'hoy'
      : `el ${fechaLarga(cita.cancelar_hasta_fecha).toLowerCase()}`;
  const whatsapp =
    cita.whatsapp &&
    enlaceWhatsapp(
      cita.whatsapp,
      `Hola, te escribo por mi cita de ${cita.servicio} del ${dia} ${aLas(cita.hora)} Soy ${cita.nombre}.`,
    );

  const cambiable = abierta && cita.en_plazo && cita.recibe_reservas;

  async function mandar(accion: 'asistencia' | 'cancelacion') {
    setPreguntando(false);
    setEnviando(true);
    avisar('');
    try {
      setCita(
        await pedir<EnlaceDeCita>(`/publico/cita/${accion}`, null, {
          metodo: 'POST',
          cabeceras: { 'X-Codigo-Cita': codigo },
          cuerpo: { visto: cita.inicio_utc },
        }),
      );
      setHecho(HECHO[accion]);
    } catch (fallo) {
      const causa = fallo instanceof ErrorApi ? fallo.codigo : '';
      avisar(AVISOS[causa] ?? NO_SE_PUDO);
      if (causa in AVISOS) recargar();
    } finally {
      setEnviando(false);
    }
  }

  if (cambiando) {
    return (
      <CambiarHora
        codigo={codigo}
        cita={cita}
        cerrar={() => setCambiando(false)}
        hecha={(nueva) => {
          setCita(nueva);
          setCambiando(false);
          avisar('');
          setHecho('Hora cambiada');
        }}
        cambio={(causa) => {
          avisar(AVISOS[causa] ?? NO_SE_PUDO);
          recargar();
        }}
      />
    );
  }

  return (
    <div className="space-y-4">
      <div className="space-y-2 text-center">
        <h1 className="text-3xl">{titulo}</h1>
        {/* Al calificar, el título ya dice en qué va: la marca sobra. */}
        {cita.calificable !== 'disponible' && cita.calificable !== 'hecha' && (
          <p className="flex flex-wrap justify-center gap-2">
            <Marca texto={texto} Icono={Icono} color={color} />
            {abierta && cita.asiste && (
              <Marca texto="Confirmaste que asistes" Icono={Check} color="text-bien" />
            )}
          </p>
        )}
        {abierta && cita.estado === 'reservada' && (
          <p className="text-suave">La barbería todavía la revisa. La hora ya está apartada.</p>
        )}
        {abierta && cita.movida && !cita.asiste && (
          <p className="text-suave">La barbería la movió. Esta es la hora nueva.</p>
        )}
      </div>
      <p role="alert" className="text-center font-bold text-alerta empty:hidden">
        {aviso}
      </p>
      {cita.calificable === 'disponible' && (
        <Calificar codigo={codigo} barbero={cita.barbero} hecha={setCita} cambio={recargar} />
      )}
      {cita.calificacion && (
        <div className="space-y-2 rounded-2xl border-2 border-borde bg-superficie px-4 py-3">
          <p className="text-sm text-suave">Tu calificación</p>
          <Estrellas valor={cita.calificacion.estrellas} />
          {cita.calificacion.comentario && (
            <p className="break-words whitespace-pre-line">{cita.calificacion.comentario}</p>
          )}
        </div>
      )}
      {cita.calificable === 'vencida' && (
        <p className="text-center text-suave">
          El plazo para calificar esta cita era de 30 días y ya pasó.
        </p>
      )}
      <Boleto
        fecha={cita.fecha}
        hora={cita.hora}
        tachado={cita.estado === 'cancelada'}
        filas={[
          ['Servicio', `${cita.servicio}, ${cita.duracion_min} min`],
          ['Barbero', cita.barbero],
          ['Valor', pesos(cita.precio, cita.moneda)],
          ['A nombre de', cita.nombre],
          ...(cita.direccion ? [['Dónde', cita.direccion]] : []),
        ]}
      />
      {cita.fidelidad && (cita.fidelidad.activo || cita.fidelidad.premio != null) && (
        <div className="rounded-2xl border-2 border-borde bg-superficie px-4 py-3">
          <MiTarjeta avance={cita.fidelidad} />
        </div>
      )}
      {abierta ? (
        <>
          {!cita.asiste && (
            <button
              type="button"
              className="boton-principal w-full"
              disabled={enviando}
              onClick={() => void mandar('asistencia')}
            >
              <Check aria-hidden size={18} />
              Confirmar que asisto
            </button>
          )}
          {cambiable && (
            <button type="button" className="boton w-full" onClick={() => setCambiando(true)}>
              <CalendarClock aria-hidden size={18} />
              Cambiar hora
            </button>
          )}
          {cita.en_plazo && (
            <button
              type="button"
              className="boton boton-peligro w-full"
              disabled={enviando}
              onClick={() => setPreguntando(true)}
            >
              Cancelar mi cita
            </button>
          )}
          <p className="text-center text-sm text-pretty text-suave">
            {cita.en_plazo
              ? `Puedes ${cambiable ? 'cambiar o cancelar' : 'cancelar'} hasta ${hasta} ${aLas(cita.cancelar_hasta_hora).replaceAll(' ', '\u00a0')}`
              : 'Ya pasó el plazo para cambiar o cancelar por aquí. Si no puedes ir, avísale a la barbería.'}
          </p>
          {whatsapp && !cita.en_plazo && (
            <a className="boton w-full" href={whatsapp}>
              Escribir por WhatsApp
            </a>
          )}
          <AvisarCita codigo={codigo} premios={cita.anuncia_premios} />
          <BotonInstalar />
          {cita.mapa && <ComoLlegar mapa={cita.mapa} ancho />}
          <BotonCalendario cita={cita} barberia={cita.barberia} enlace={enlaceCita(codigo)} />
          {whatsapp && cita.en_plazo && (
            <a className="boton w-full" href={whatsapp}>
              Escribir a la barbería
            </a>
          )}
        </>
      ) : (
        <Link
          className={`w-full ${cita.calificable === 'disponible' ? 'boton' : 'boton-principal'}`}
          to={`/b/${cita.slug}`}
        >
          Reservar otra cita
        </Link>
      )}
      <RecordarVolver codigo={codigo} />
      {/* Al final: no compite con confirmar. Las que ya pasaron entran al historial. */}
      <BotonGuardar codigo={codigo} />
      {preguntando && (
        <Hoja titulo="¿Cancelar tu cita?" cerrar={() => setPreguntando(false)}>
          <h2 className="text-xl">¿Cancelar tu cita?</h2>
          <p>Tu hora, {hora12(cita.hora)}, queda libre para otra persona.</p>
          <button
            type="button"
            className="boton boton-peligro w-full"
            onClick={() => void mandar('cancelacion')}
          >
            Sí, cancelar mi cita
          </button>
          <button
            type="button"
            data-foco
            className="boton w-full"
            onClick={() => setPreguntando(false)}
          >
            No, dejarla
          </button>
        </Hoja>
      )}
      <Tostada aviso={hecho} quitar={quitarHecho} />
    </div>
  );
}
