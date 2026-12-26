import { ChevronLeft } from 'lucide-react';
import { Link } from 'react-router';

export function Volver({ a, state, children }: { a: string; state?: unknown; children: string }) {
  return (
    <Link
      to={a}
      state={state}
      className="inline-flex min-h-11 items-center gap-1 font-bold text-acento"
    >
      <ChevronLeft aria-hidden size={18} />
      {children}
    </Link>
  );
}
