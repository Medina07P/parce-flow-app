import { Eye, EyeOff } from 'lucide-react';
import { useId, useState } from 'react';

/** Campo de contraseña con botón para verla u ocultarla. */
export function CampoClave({
  etiqueta,
  autoComplete,
  valor,
  alCambiar,
}: {
  etiqueta: string;
  autoComplete: 'new-password' | 'current-password';
  valor: string;
  alCambiar: (valor: string) => void;
}) {
  const id = useId();
  const [visible, setVisible] = useState(false);
  const Icono = visible ? EyeOff : Eye;
  return (
    <div className="space-y-1">
      <label htmlFor={id} className="block font-bold">
        {etiqueta}
      </label>
      <div className="relative">
        <input
          id={id}
          className="campo pr-14"
          type={visible ? 'text' : 'password'}
          autoComplete={autoComplete}
          required
          minLength={6}
          value={valor}
          onChange={(e) => alCambiar(e.target.value)}
        />
        <button
          type="button"
          aria-label={`${visible ? 'Ocultar' : 'Mostrar'} ${etiqueta.toLowerCase()}`}
          aria-controls={id}
          className="absolute inset-y-0 right-0 grid w-12 cursor-pointer place-items-center rounded-2xl text-suave"
          onClick={() => setVisible(!visible)}
        >
          <Icono aria-hidden size={20} />
        </button>
      </div>
    </div>
  );
}
