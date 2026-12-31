import { Check } from 'lucide-react';
import type { InputHTMLAttributes, ReactNode } from 'react';

/** Una opción de un grupo de botones (`radio` o `checkbox`). */
export function Opcion({ children, ...props }: InputHTMLAttributes<HTMLInputElement>) {
  return (
    <label className="relative inline-flex min-h-11 cursor-pointer items-center gap-1 rounded-[1.375rem] border-2 border-borde bg-superficie px-4 has-checked:border-texto has-checked:bg-texto has-checked:font-bold has-checked:text-fondo has-focus-visible:outline-3 has-focus-visible:outline-acento">
      <input {...props} className="peer absolute opacity-0" />
      <Check aria-hidden size={16} className="hidden shrink-0 peer-checked:block" />
      {children}
    </label>
  );
}

export function Interruptor({
  titulo,
  ayuda,
  activo,
  cambiar,
}: {
  titulo: string;
  ayuda: ReactNode;
  activo: boolean;
  cambiar: (activo: boolean) => void;
}) {
  return (
    <label className="flex min-h-14 cursor-pointer items-center justify-between gap-3">
      <span>
        <span className="block font-bold">{titulo}</span>
        <span className="block text-sm text-suave">{ayuda}</span>
      </span>
      <input
        type="checkbox"
        role="switch"
        className="relative h-8 w-14 shrink-0 cursor-pointer appearance-none rounded-full border-2 border-suave bg-superficie after:absolute after:top-1 after:left-1 after:size-5 after:rounded-full after:bg-suave after:transition-transform checked:border-acento checked:bg-relleno checked:after:translate-x-6 checked:after:bg-sobre-relleno"
        checked={activo}
        onChange={(e) => cambiar(e.target.checked)}
      />
    </label>
  );
}
