import { Cake } from 'lucide-react';
import type { Cumpleanero, PanelBarberia } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { enlaceE164 } from '../../api/whatsapp';
import { diaLargo } from '../clientes/textos';
import { cortesiaEnPalabras } from './textos';

/** Quienes hoy están en su semana de cumpleaños; sin nadie no aparece. */
export function Cumpleanos({ barberia }: { barberia: PanelBarberia }) {
  const [estado] = useRecurso<Cumpleanero[]>(`/barberias/${barberia.id}/cumpleanos`);
  if (estado.estado !== 'listo' || estado.datos.length === 0) return null;
  return (
    <section className="tarjeta space-y-2 p-4">
      <h2 className="flex items-center gap-2 text-xl">
        <Cake aria-hidden size={20} />
        Cumpleaños de la semana
      </h2>
      <ul className="space-y-3">
        {estado.datos.map((c) => (
          <li key={c.id} className="space-y-1">
            <p className="font-bold break-words">
              {c.nombre} {c.apellido}
            </p>
            <p className="text-sm text-suave">
              {c.entregada ? 'Cortesía entregada' : `Hasta el ${diaLargo(c.hasta)}`}
            </p>
            <a
              className="boton w-full"
              target="_blank"
              rel="noopener noreferrer"
              href={enlaceE164(
                c.celular,
                c.entregada
                  ? `Hola ${c.nombre}, ¡feliz cumpleaños!`
                  : `Hola ${c.nombre}, ¡feliz cumpleaños! En ${barberia.nombre} tienes un regalo: ${cortesiaEnPalabras(c)}. Vale hasta el ${diaLargo(c.hasta)}.`,
              )}
            >
              Escribir por WhatsApp
            </a>
          </li>
        ))}
      </ul>
    </section>
  );
}
