import { Check, ChevronDown, Copy, MessageCircle } from 'lucide-react';
import { useState } from 'react';

/** Textos listos para llevar clientes al enlace de reservas (spec 20 §11). */
export function Compartir({ nombre, slug }: { nombre: string; slug: string }) {
  const enlace = `${window.location.origin}/b/${slug}`;
  const whatsapp = `Ya puedes reservar tu turno en ${nombre} desde el celular: ${enlace}`;
  const instagram = `Reserva tu turno en ${nombre}. El enlace está en el perfil: ${enlace}`;
  const [copiado, setCopiado] = useState(false);

  async function copiar() {
    try {
      await navigator.clipboard.writeText(instagram);
      setCopiado(true);
    } catch {
      setCopiado(false);
    }
  }

  return (
    <details className="tarjeta group px-4">
      <summary className="flex min-h-12 cursor-pointer items-center justify-between gap-2 font-bold">
        Compartir mi enlace
        <ChevronDown aria-hidden size={20} className="shrink-0 group-open:rotate-180" />
      </summary>
      <div className="space-y-3 pb-4">
        <p className="text-sm break-words text-suave">{whatsapp}</p>
        <a
          className="boton w-full"
          href={`https://wa.me/?text=${encodeURIComponent(whatsapp)}`}
          target="_blank"
          rel="noopener noreferrer"
        >
          <MessageCircle aria-hidden size={18} />
          Enviar por WhatsApp
        </a>
        <p className="text-sm break-words text-suave">{instagram}</p>
        <button
          type="button"
          className="boton w-full whitespace-normal"
          onClick={() => void copiar()}
        >
          {copiado ? <Check aria-hidden size={18} /> : <Copy aria-hidden size={18} />}
          {copiado ? 'Texto copiado' : 'Copiar texto para Instagram'}
        </button>
        <h2 className="pt-3 text-lg">En Google</h2>
        <ol className="list-decimal space-y-1 pl-5 text-sm break-words">
          <li>Busca tu barbería en Google con la cuenta que administra tu Perfil de Empresa.</li>
          <li>Toca «Reservas». En Google Maps, toca primero «Editar perfil».</li>
          <li>Toca «Añadir enlace», pega {enlace} y guarda.</li>
          <li>Si no te aparece «Reservas», ponlo como sitio web de tu barbería.</li>
        </ol>
      </div>
    </details>
  );
}
