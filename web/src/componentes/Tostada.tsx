import { CircleCheck } from 'lucide-react';
import { useEffect } from 'react';

/** Un aviso corto encima del menú, que se va solo. */
export function Tostada({ aviso, quitar }: { aviso: string; quitar: () => void }) {
  useEffect(() => {
    if (!aviso) return;
    const reloj = setTimeout(quitar, 2500);
    return () => clearTimeout(reloj);
  }, [aviso, quitar]);
  return (
    <p
      role="status"
      className="fixed bottom-[calc(5rem+env(safe-area-inset-bottom))] left-1/2 z-10 flex w-max max-w-[calc(100%-2rem)] -translate-x-1/2 group-has-data-flotante/marco:bottom-[calc(9rem+env(safe-area-inset-bottom))] items-center gap-2 rounded-full bg-texto px-4 py-2 font-bold text-fondo empty:hidden"
    >
      {aviso && (
        <>
          <CircleCheck aria-hidden size={18} className="shrink-0" />
          {aviso}
        </>
      )}
    </p>
  );
}
