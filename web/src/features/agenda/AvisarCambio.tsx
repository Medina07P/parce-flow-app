import { X } from 'lucide-react';
import { Hoja } from '../../componentes/Hoja';

interface Props {
  nombre: string;
  texto: string;
  enlace: string;
  cerrar: () => void;
}

/** Tras reprogramar: el mensaje ya escrito, para enviarlo desde WhatsApp. */
export function AvisarCambio({ nombre, texto, enlace, cerrar }: Props) {
  const titulo = `Avísale a ${nombre.split(' ')[0]}`;
  return (
    <Hoja titulo={titulo} cerrar={cerrar}>
      <div className="flex items-start justify-between gap-3">
        <h2 className="min-w-0 text-xl">{titulo}</h2>
        <button
          type="button"
          aria-label="Cerrar"
          className="boton size-11 min-h-11 shrink-0 px-0"
          onClick={cerrar}
        >
          <X aria-hidden size={20} />
        </button>
      </div>
      <p className="rounded-2xl rounded-bl-sm border-2 border-borde bg-superficie px-3.5 py-3 break-words whitespace-pre-line">
        {texto}
      </p>
      <a
        data-foco
        className="boton-principal h-auto w-full py-2 text-center whitespace-normal"
        href={enlace}
        target="_blank"
        rel="noopener noreferrer"
        onClick={cerrar}
      >
        Avisar el cambio por WhatsApp
      </a>
      <button type="button" className="boton w-full" onClick={cerrar}>
        Ahora no
      </button>
    </Hoja>
  );
}
