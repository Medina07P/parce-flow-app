import { Check } from 'lucide-react';
import { useEffect, useRef, type InputHTMLAttributes, type ReactNode } from 'react';

/** Una sección numerada. Al aparecer (salvo la primera) se trae a la vista. */
export function Paso({
  numero,
  titulo,
  children,
}: {
  numero: number;
  titulo: string;
  children: ReactNode;
}) {
  const seccion = useRef<HTMLElement>(null);
  useEffect(() => {
    if (numero === 1) return;
    const quieto = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
    seccion.current?.scrollIntoView?.({ behavior: quieto ? 'auto' : 'smooth', block: 'start' });
  }, [numero]);

  return (
    <section
      ref={seccion}
      className="scroll-mt-2 border-t-2 border-borde pt-5 first:border-t-0 first:pt-0"
    >
      <h2 className="mb-3 flex items-center gap-2 text-xl">
        <span
          aria-hidden="true"
          className="grid size-8 place-items-center rounded-xl border-2 border-texto text-base"
        >
          {numero}
        </span>
        {titulo}
      </h2>
      {children}
    </section>
  );
}

/** Una tarjeta elegible: es un `radio`. */
export function Tarjeta({
  inicio,
  titulo,
  detalle,
  ...radio
}: InputHTMLAttributes<HTMLInputElement> & {
  inicio?: ReactNode;
  titulo: string;
  detalle?: ReactNode;
}) {
  return (
    <label className="relative flex min-h-16 cursor-pointer items-center gap-3 rounded-2xl border-2 border-borde bg-superficie px-3.5 py-2.5 has-checked:border-texto has-checked:ring-1 has-checked:ring-texto has-checked:ring-inset has-focus-visible:outline-3 has-focus-visible:outline-acento">
      <input {...radio} type="radio" className="peer absolute opacity-0" />
      {inicio}
      <span className="min-w-0 flex-1">
        <span className="block font-titulo text-lg leading-tight font-extrabold">{titulo}</span>
        {detalle && <span className="block text-sm leading-snug text-suave">{detalle}</span>}
      </span>
      <Check aria-hidden size={22} className="invisible shrink-0 peer-checked:visible" />
    </label>
  );
}
