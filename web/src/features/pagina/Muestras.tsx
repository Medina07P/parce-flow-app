import { Check } from 'lucide-react';
import { PALETAS } from './paletas';

/** Las muestras de color. Se ven con su paleta; el panel sigue con la de parce-flow. */
export function Muestras({ valor, cambiar }: { valor: string; cambiar: (id: string) => void }) {
  return (
    <fieldset>
      <legend className="font-bold">Colores de tu página</legend>
      <div className="mt-2 grid grid-cols-2 gap-2">
        {PALETAS.map(({ id, nombre, acento, franja }) => (
          <label
            key={id}
            className="grid cursor-pointer gap-2 rounded-2xl border-2 border-borde bg-superficie p-2 font-bold has-checked:border-texto has-checked:shadow-[inset_0_0_0_1px_var(--texto)] has-focus-visible:outline-3 has-focus-visible:outline-acento"
          >
            <input
              type="radio"
              name="paleta"
              className="peer sr-only"
              checked={valor === id}
              onChange={() => cambiar(id)}
            />
            <span
              aria-hidden
              className="grid h-6.5 grid-rows-[2fr_1fr_1fr_2fr] overflow-hidden rounded-lg"
            >
              {franja.map((color, i) => (
                <span key={i} style={{ background: color }} />
              ))}
            </span>
            <span className="flex items-center justify-between gap-1.5 peer-checked:[&_svg]:visible">
              {nombre}
              <span
                aria-hidden
                className="grid size-7 shrink-0 place-items-center rounded-lg text-white"
                style={{ background: acento }}
              >
                <Check size={18} className="invisible" />
              </span>
            </span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}
