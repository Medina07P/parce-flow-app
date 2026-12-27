import { useRef, useState } from 'react';
import { claveNueva } from '../../api/clave';
import type { NotaCliente } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { diaLargo } from './textos';

interface Props {
  ruta: string;
  nota: NotaCliente;
  nombre: string;
  pedirNota: () => Promise<NotaCliente>;
  guardada: (nota: NotaCliente) => void;
  /** En la ficha el editor sube en su hoja; dentro de la hoja de una cita va ahí mismo. */
  enHoja?: boolean;
}

export function NotaGustos({ ruta, nota, nombre, pedirNota, guardada, enHoja }: Props) {
  const [vista, setVista] = useState(nota);
  const [texto, setTexto] = useState<string | null>(null);
  const { enviar, enviando, error, olvidar } = useEnvio();
  const clave = useRef('');

  const cerrar = () => {
    olvidar();
    setTexto(null);
  };

  async function guardar() {
    clave.current ||= claveNueva();
    const quedo = await enviar<NotaCliente>(
      ruta,
      {
        metodo: 'PUT',
        cuerpo: { vista: vista.texto, nota: texto },
        cabeceras: { 'Idempotency-Key': clave.current },
      },
      (fallo) => {
        // Sin conexión no se sabe si llegó: el reintento lleva la misma clave.
        if (fallo.codigo === 'sin_conexion') return;
        clave.current = '';
        if (fallo.codigo !== 'nota_cambio') return;
        pedirNota().then(
          (nueva) => {
            setVista(nueva);
            setTexto(nueva.texto);
          },
          // Si tampoco se puede leer, lo escrito se queda; al reintentar se vuelve a pedir.
          () => {},
        );
      },
    );
    if (!quedo) return;
    clave.current = '';
    setVista(quedo);
    setTexto(null);
    guardada(quedo);
  }

  const editor = texto !== null && (
    <div className="space-y-3">
      <Mensaje error={error} />
      <label className="block space-y-1 font-bold">
        Nota
        <textarea
          className="campo resize-y py-2"
          rows={4}
          // Dentro de la hoja de una cita el botón que se tocó desaparece: el foco sigue aquí.
          autoFocus={!enHoja}
          maxLength={300}
          value={texto}
          onChange={(e) => {
            clave.current = '';
            setTexto(e.target.value);
          }}
        />
      </label>
      <p className="text-sm text-suave">
        Solo gustos del corte. No anotes datos de salud ni opiniones sobre la persona.
      </p>
      <button
        type="button"
        className="boton-principal w-full"
        disabled={enviando}
        onClick={() => void guardar()}
      >
        Guardar nota
      </button>
      <button type="button" className="boton w-full" onClick={cerrar}>
        {/* Dentro de la hoja de una cita, «Cerrar» ya es la equis que cierra la cita. */}
        {enHoja ? 'Cerrar' : 'Dejar como estaba'}
      </button>
    </div>
  );
  const cambiada =
    vista.cambiada && `La cambió ${vista.autor ?? 'el dueño'} el ${diaLargo(vista.cambiada)}`;

  return (
    <section className="space-y-3 border-t-2 border-borde pt-4">
      <h2 className="text-xl">Gustos</h2>
      {!enHoja && editor ? (
        editor
      ) : (
        <>
          {vista.texto ? (
            <>
              <p className="rounded-2xl rounded-bl-sm border-2 border-borde bg-superficie px-3.5 py-3 break-words whitespace-pre-wrap">
                {vista.texto}
              </p>
              {cambiada && <p className="text-sm text-suave">{cambiada}</p>}
            </>
          ) : (
            <p className="text-suave">Nada anotado todavía.</p>
          )}
          <button type="button" className="boton w-full" onClick={() => setTexto(vista.texto)}>
            {vista.texto ? 'Editar nota' : 'Anotar gustos'}
          </button>
        </>
      )}
      {enHoja && editor && (
        <Hoja titulo={`Gustos de ${nombre}`} cerrar={cerrar}>
          <h2 className="text-xl">Gustos de {nombre}</h2>
          {editor}
        </Hoja>
      )}
    </section>
  );
}
