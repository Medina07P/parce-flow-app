import { useCallback, useRef, useState } from 'react';
import { useParams } from 'react-router';
import { claveNueva } from '../../api/clave';
import { pedir } from '../../api/cliente';
import type { CitaCliente, FichaCliente, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { enlaceE164 } from '../../api/whatsapp';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { Tostada } from '../../componentes/Tostada';
import { Volver } from '../../componentes/Volver';
import { useSesion } from '../../sesion/contexto';
import { InsigniaCita } from '../agenda/InsigniaCita';
import { veces } from '../agenda/textos';
import { celularLegible } from '../agenda/textos';
import { hora12 } from '../horario/horas';
import { TarjetaDeCliente } from '../fidelidad/TarjetaDeCliente';
import { ConBarberia } from '../panel/ConBarberia';
import { fechaLarga, pesos } from '../reserva/textos';
import { EditarCliente } from './EditarCliente';
import { NotaGustos } from './NotaGustos';
import { diaLargo } from './textos';

export function Ficha() {
  return <ConBarberia>{(barberia) => <DeCliente barberia={barberia} />}</ConBarberia>;
}

/** Cada renglón abre la cita en la agenda de su día. */
function Citas({ barberia, citas }: { barberia: PanelBarberia; citas: CitaCliente[] }) {
  return (
    <ul className="space-y-2">
      {citas.map((c) => (
        <Renglon
          key={c.id}
          a={`/b/${barberia.slug}/panel?fecha=${c.fecha}`}
          state={{ cita: c.id, barbero: c.barbero_id }}
        >
          <Titulo>
            {c.por_venir ? `${fechaLarga(c.fecha)}, ${hora12(c.hora)}` : diaLargo(c.fecha)}
          </Titulo>
          <span className="block text-sm text-suave">
            {c.servicio} · {c.barbero} · {pesos(c.precio, barberia.moneda)}
          </span>
          <InsigniaCita estado={c.estado} />
        </Renglon>
      ))}
    </ul>
  );
}

function DeCliente({ barberia }: { barberia: PanelBarberia }) {
  const { clid } = useParams();
  const { auth } = useSesion();
  const ruta = `/barberias/${barberia.id}/clientes/${clid}`;
  const [ficha, reintentar, recargar] = useRecurso<FichaCliente>(ruta);
  const [pidiendo, setPidiendo] = useState(false);
  const [hecho, setHecho] = useState(false);
  const [editando, setEditando] = useState(false);
  const [aviso, setAviso] = useState('');
  const quitarAviso = useCallback(() => setAviso(''), []);
  const { enviar, enviando, error, olvidar } = useEnvio();
  const clave = useRef('');
  const volver = <Volver a={`/b/${barberia.slug}/clientes`}>Clientes</Volver>;

  if (hecho) {
    return (
      <section className="space-y-4">
        {volver}
        <div className="space-y-2 text-center">
          <h1 className="text-2xl">Cliente anonimizado</h1>
          <p className="text-suave">
            Sus citas quedaron sin nombre. Los respaldos cifrados conservan sus datos hasta 12
            meses.
          </p>
        </div>
      </section>
    );
  }
  if (ficha.estado === 'error') {
    return <AvisoError codigo={ficha.codigo} reintentar={reintentar} />;
  }
  if (ficha.estado === 'cargando') return <Cargando />;

  const c = ficha.datos;
  // Llegan de la más reciente a la más antigua; lo que viene se lee al revés.
  const porVenir = c.citas.filter((x) => x.por_venir).reverse();
  const historial = c.citas.filter((x) => !x.por_venir);
  const nombre = `${c.nombre} ${c.apellido}`.trim();
  const { barbero, servicio, ultima_visita, inasistencias } = c.resumen;
  const datos = [
    ['Suele ir con', barbero],
    ['Suele pedir', servicio],
    ['Última visita', ultima_visita && diaLargo(ultima_visita)],
    ['No asistió', inasistencias && veces(inasistencias)],
  ].filter(([, valor]) => valor);

  const cerrar = () => {
    olvidar();
    setPidiendo(false);
    clave.current = '';
  };

  async function anonimizar() {
    clave.current ||= claveNueva();
    const quedo = await enviar(
      ruta,
      { metodo: 'DELETE', cabeceras: { 'Idempotency-Key': clave.current } },
      (fallo) => fallo.codigo === 'cliente_con_citas' && recargar(),
    );
    if (quedo) setHecho(true);
  }

  return (
    <section className="space-y-4">
      {volver}
      <div className="flex items-start justify-between gap-3">
        <div className="min-w-0">
          <h1 className="text-2xl break-words">{nombre}</h1>
          <p className="text-suave">{celularLegible(c.celular)}</p>
        </div>
        <button type="button" className="boton shrink-0" onClick={() => setEditando(true)}>
          Editar
        </button>
      </div>
      <a
        className="boton w-full"
        href={enlaceE164(c.celular, `Hola ${c.nombre}.`)}
        target="_blank"
        rel="noopener noreferrer"
      >
        Escribir por WhatsApp
      </a>
      <NotaGustos
        key={c.id}
        enHoja
        ruta={`${ruta}/nota`}
        nota={c.nota}
        nombre={c.nombre}
        pedirNota={async () => (await pedir<FichaCliente>(ruta, await auth.token())).nota}
        guardada={() => {
          setAviso('Nota guardada');
          recargar();
        }}
      />
      <section className="space-y-2 border-t border-borde pt-4">
        <h2 className="text-xl">Resumen</h2>
        {!ultima_visita && <p className="text-suave">Todavía no hay visitas.</p>}
        {datos.length > 0 && (
          <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-4 gap-y-2">
            {datos.map(([titulo, valor]) => (
              <div key={titulo} className="col-span-2 grid grid-cols-subgrid">
                <dt className="text-suave">{titulo}</dt>
                <dd className="text-right font-bold break-words">{valor}</dd>
              </div>
            ))}
          </dl>
        )}
      </section>
      <TarjetaDeCliente barberia={barberia.id} cliente={c.id} />
      {porVenir.length > 0 && (
        <section className="space-y-2 border-t border-borde pt-4">
          <h2 className="text-xl">Citas por venir</h2>
          <Citas barberia={barberia} citas={porVenir} />
        </section>
      )}
      {historial.length > 0 && (
        <section className="space-y-2 border-t border-borde pt-4">
          <h2 className="text-xl">Historial</h2>
          <Citas barberia={barberia} citas={historial} />
        </section>
      )}
      <section className="space-y-3 border-t border-borde pt-4">
        <h2 className="text-xl">Datos del cliente</h2>
        <p className="text-suave">Si pide que borres sus datos, anonimízalo.</p>
        <button
          type="button"
          className="boton boton-peligro w-full"
          onClick={() => setPidiendo(true)}
        >
          Anonimizar cliente
        </button>
      </section>
      {pidiendo && porVenir.length > 0 && (
        <Hoja titulo="Primero resuelve sus citas" cerrar={cerrar}>
          <h2 className="text-xl">Primero resuelve sus citas</h2>
          <p>
            {porVenir.length === 1
              ? `${c.nombre} tiene una cita por venir. Cancélala o espera a que pase.`
              : `${c.nombre} tiene ${porVenir.length} citas por venir. Cancélalas o espera a que pasen.`}
          </p>
          <Citas barberia={barberia} citas={porVenir} />
          <button type="button" data-foco className="boton w-full" onClick={cerrar}>
            Entendido
          </button>
        </Hoja>
      )}
      {pidiendo && porVenir.length === 0 && (
        <Hoja titulo={`¿Anonimizar a ${nombre}?`} cerrar={cerrar}>
          <h2 className="text-xl">¿Anonimizar a {nombre}?</h2>
          <p>
            Se borran su nombre, su celular, su nota, los comentarios de sus citas y sus premios.
            Las citas quedan sin nombre, con fecha, servicio y valor.
          </p>
          <p className="font-bold">No se puede deshacer.</p>
          <Mensaje error={error} />
          <button
            type="button"
            className="boton boton-peligro w-full"
            disabled={enviando}
            onClick={() => void anonimizar()}
          >
            Sí, anonimizar
          </button>
          <button type="button" data-foco className="boton w-full" onClick={cerrar}>
            No, conservarlo
          </button>
        </Hoja>
      )}
      {editando && (
        <EditarCliente
          ruta={ruta}
          cliente={c}
          cerrar={() => setEditando(false)}
          guardado={() => {
            setEditando(false);
            setAviso('Datos guardados');
            recargar();
          }}
        />
      )}
      <Tostada aviso={aviso} quitar={quitarAviso} />
    </section>
  );
}
