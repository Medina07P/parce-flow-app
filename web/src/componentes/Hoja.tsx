import { useEffect, useRef, type ReactNode } from 'react';

interface Props {
  titulo: string;
  cerrar: () => void;
  children: ReactNode;
}

/** Una hoja que sube desde abajo. Si no cabe, se desplaza por dentro. */
export function Hoja({ titulo, cerrar, children }: Props) {
  const dialogo = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    dialogo.current?.showModal();
    // El foco va a lo que no hace daño, si la hoja dice cuál es.
    dialogo.current?.querySelector<HTMLElement>('[data-foco]')?.focus();
  }, []);
  return (
    <dialog
      ref={dialogo}
      aria-label={titulo}
      onCancel={cerrar}
      // Un toque fuera de la hoja cae en el propio diálogo.
      onClick={(e) => e.target === e.currentTarget && cerrar()}
      className="mx-auto mt-auto mb-0 max-h-[92dvh] w-full max-w-md overflow-y-auto overscroll-contain rounded-t-3xl border-2 border-b-0 border-texto bg-fondo p-0 text-texto backdrop:bg-[rgb(9_13_28/0.6)]"
    >
      <div className="space-y-4 px-4 pt-5 pb-[calc(1.25rem+env(safe-area-inset-bottom))]">
        {children}
      </div>
    </dialog>
  );
}
