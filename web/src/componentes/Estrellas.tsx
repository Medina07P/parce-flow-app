import { Star } from 'lucide-react';

/** Una estrella, llena o vacía. */
export function Estrella({ llena, tamano }: { llena: boolean; tamano: number }) {
  return (
    <Star
      aria-hidden
      size={tamano}
      className={llena ? 'fill-acento text-acento' : 'text-suave'}
    />
  );
}

export function Estrellas({ valor, tamano = 18 }: { valor: number; tamano?: number }) {
  const llenas = Math.round(valor);
  return (
    <span role="img" aria-label={`${llenas} de 5 estrellas`} className="inline-flex gap-0.5">
      {[1, 2, 3, 4, 5].map((n) => (
        <Estrella key={n} llena={n <= llenas} tamano={tamano} />
      ))}
    </span>
  );
}
