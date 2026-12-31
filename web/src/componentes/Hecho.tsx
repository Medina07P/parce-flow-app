import { CircleCheck } from 'lucide-react';

/** Confirma que el cambio se guardó. */
export function Hecho({ aviso }: { aviso?: string }) {
  return (
    <p role="status" className="flex items-center gap-2 font-bold text-bien empty:hidden">
      {aviso && (
        <>
          <CircleCheck aria-hidden size={18} />
          {aviso}
        </>
      )}
    </p>
  );
}
