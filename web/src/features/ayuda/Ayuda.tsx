import { ChevronDown, Mail, MessageCircle } from 'lucide-react';
import { useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import type { Yo } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { enlaceE164 } from '../../api/whatsapp';
import { CopiarEnlace } from '../../componentes/CopiarEnlace';
import { Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';
import { buscar } from './buscar';
import { porId, TEMAS, type Publico, type Respuesta } from './temas';

const SOPORTE = 'soporte@parceflow.com';
const WHATSAPP = '+573014518350';

export function Ayuda() {
  // Sin sesión no se pregunta nada al servidor.
  return useSesion().usuario ? <ConSesion /> : <Manual publico="cliente" />;
}

function ConSesion() {
  const [yo] = useRecurso<Yo>('/yo');
  if (yo.estado === 'cargando') return <Cargando />;
  // Si no se puede saber quién es, la ayuda del cliente igual sirve.
  const roles = yo.estado === 'listo' ? yo.datos.barberias.map((b) => b.rol) : [];
  const publico = roles.includes('dueno')
    ? 'dueno'
    : roles.includes('barbero')
      ? 'barbero'
      : 'cliente';
  return <Manual publico={publico} />;
}

function Manual({ publico }: { publico: Publico }) {
  const { id } = useParams();
  const ir = useNavigate();
  const [texto, setTexto] = useState('');
  const propios = TEMAS[publico];
  const pedida = id ? porId(id) : undefined;
  const ajena =
    pedida && !propios.some((tema) => tema.respuestas.includes(pedida)) ? pedida : undefined;
  const temas = buscar(propios, texto);

  const pregunta = (respuesta: Respuesta) => (
    <details
      key={respuesta.id}
      open={respuesta.id === id}
      className="group rounded-2xl border-2 border-borde bg-superficie"
    >
      <summary
        className="flex min-h-12 cursor-pointer list-none items-center gap-2 px-3.5 py-2 font-bold"
        onClick={(e) => {
          // La dirección manda: así la respuesta abierta se puede copiar.
          e.preventDefault();
          void ir(respuesta.id === id ? '/ayuda' : `/ayuda/${respuesta.id}`, { replace: true });
        }}
      >
        <span className="min-w-0 flex-1">{respuesta.pregunta}</span>
        <ChevronDown aria-hidden size={18} className="shrink-0 group-open:rotate-180" />
      </summary>
      <div className="space-y-3 px-3.5 pb-3.5">
        <ol className="list-decimal space-y-1 pl-5">
          {respuesta.pasos.map((paso) => (
            <li key={paso}>{paso}</li>
          ))}
        </ol>
        <CopiarEnlace texto="Copiar enlace a esta respuesta" ruta={`/ayuda/${respuesta.id}`} />
      </div>
    </details>
  );

  return (
    <section className="space-y-5">
      <h1 className="text-2xl">Ayuda</h1>
      {ajena ? (
        <>
          {pregunta(ajena)}
          <Link to="/ayuda" className="inline-flex min-h-11 items-center font-bold text-acento">
            Ver toda la ayuda
          </Link>
        </>
      ) : (
        <>
          <label className="block font-bold">
            Buscar en la ayuda
            <input
              type="search"
              className="campo mt-1 block"
              value={texto}
              onChange={(e) => setTexto(e.target.value)}
            />
          </label>
          {temas.length === 0 && <p>No encontramos nada con esas palabras.</p>}
          {temas.map((tema) => (
            <section key={tema.titulo} className="space-y-2">
              <h2 className="text-xl">{tema.titulo}</h2>
              {tema.respuestas.map(pregunta)}
            </section>
          ))}
        </>
      )}
      <Contacto soporte={publico !== 'cliente' || id === 'registrar-mi-barberia'} />
    </section>
  );
}

function Contacto({ soporte }: { soporte: boolean }) {
  if (!soporte) {
    return <p className="text-suave">Las dudas sobre tu cita son con la barbería: escríbele.</p>;
  }
  return (
    <div className="space-y-2">
      <h2 className="text-xl">¿No lo encontraste?</h2>
      <a
        className="boton-principal w-full"
        href={enlaceE164(WHATSAPP, 'Hola, necesito ayuda con parce-flow.')}
        target="_blank"
        rel="noopener noreferrer"
      >
        <MessageCircle aria-hidden size={18} />
        Escríbenos por WhatsApp
      </a>
      <p className="flex min-h-11 items-center justify-center gap-2">
        <Mail aria-hidden size={18} />
        <a
          className="inline-flex min-h-11 min-w-0 items-center font-bold break-all text-acento underline"
          href={`mailto:${SOPORTE}`}
        >
          {SOPORTE}
        </a>
      </p>
    </div>
  );
}
