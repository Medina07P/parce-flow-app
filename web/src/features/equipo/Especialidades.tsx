import { Plus, X } from 'lucide-react';
import { useState } from 'react';

const SUGERIDAS = ['Degradado', 'Barba', 'Diseños', 'Corte clásico', 'Niños', 'Color', 'Cejas'];
const TOPE = 6;
const CHIP = 'inline-flex min-h-11 items-center gap-1.5 rounded-full border-2 px-3.5';

export function Especialidades({
  valor,
  cambiar,
}: {
  valor: string[];
  cambiar: (valor: string[]) => void;
}) {
  const [otra, setOtra] = useState('');
  const lleno = valor.length >= TOPE;
  const esta = (texto: string) => valor.some((v) => v.toLowerCase() === texto.toLowerCase());

  function poner(texto: string) {
    const limpio = texto.trim().replace(/\s+/g, ' ');
    if (!limpio || lleno || esta(limpio)) return;
    cambiar([...valor, limpio]);
  }

  return (
    <fieldset>
      <legend className="font-bold">
        Especialidades{' '}
        <span className="text-suave tabular-nums">
          {valor.length} de {TOPE}
        </span>
      </legend>
      <div className="mt-1 flex flex-wrap gap-2">
        {valor.map((v) => (
          <button
            key={v}
            type="button"
            className={`${CHIP} border-texto bg-texto font-bold text-fondo`}
            aria-label={`Quitar ${v}`}
            onClick={() => cambiar(valor.filter((x) => x !== v))}
          >
            {v}
            <X aria-hidden size={14} />
          </button>
        ))}
        {!lleno &&
          SUGERIDAS.filter((s) => !esta(s)).map((s) => (
            <button
              key={s}
              type="button"
              className={`${CHIP} border-dashed border-borde`}
              onClick={() => poner(s)}
            >
              <Plus aria-hidden size={14} />
              {s}
            </button>
          ))}
      </div>
      {lleno ? (
        <p className="mt-1 text-sm text-suave">Quita una para agregar otra.</p>
      ) : (
        <div className="mt-2 flex items-end gap-2">
          <label className="min-w-0 flex-1 font-bold">
            Otra
            <input
              className="campo mt-1"
              maxLength={24}
              value={otra}
              onChange={(e) => setOtra(e.target.value)}
              onKeyDown={(e) => {
                if (e.key !== 'Enter') return;
                e.preventDefault();
                poner(otra);
                setOtra('');
              }}
            />
          </label>
          <button
            type="button"
            className="boton"
            onClick={() => {
              poner(otra);
              setOtra('');
            }}
          >
            Agregar
          </button>
        </div>
      )}
    </fieldset>
  );
}
