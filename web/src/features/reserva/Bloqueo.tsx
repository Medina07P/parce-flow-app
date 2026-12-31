import type { LucideIcon } from 'lucide-react';
import { enlaceWhatsapp } from '../../api/whatsapp';

export function Bloqueo({
  Icono,
  titulo,
  texto,
  whatsapp,
}: {
  Icono: LucideIcon;
  titulo: string;
  texto: string;
  whatsapp?: string | null;
}) {
  return (
    <section className="flex flex-col items-center gap-4 pt-8 text-center">
      <span className="grid size-28 place-items-center rounded-3xl bg-borde">
        <Icono aria-hidden size={52} />
      </span>
      <h1 className="text-3xl">{titulo}</h1>
      <p className="text-suave">{texto}</p>
      {whatsapp && (
        <a
          className="boton-principal w-full"
          href={enlaceWhatsapp(whatsapp, 'Hola, quiero agendar una cita.')}
        >
          Escribir por WhatsApp
        </a>
      )}
    </section>
  );
}
