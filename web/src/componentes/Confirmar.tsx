import { useEffect, useRef } from 'react';

interface Props {
  titulo: string;
  detalle: string;
  si: string;
  no?: string;
  confirmar: () => void;
  volver: () => void;
}

export function Confirmar({ titulo, detalle, si, no = 'No, volver', confirmar, volver }: Props) {
  const dialogo = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    dialogo.current?.showModal();
    // El foco va a lo que no hace daño: un Enter de más no borra nada.
    dialogo.current?.querySelector<HTMLElement>('[data-foco]')?.focus();
  }, []);
  return (
    <dialog
      ref={dialogo}
      aria-labelledby="confirmar-titulo"
      onCancel={volver}
      className="m-auto w-[min(22rem,calc(100%-2rem))] space-y-3 rounded-[1.375rem] border border-borde bg-superficie p-5 text-texto backdrop:bg-black/60"
    >
      <h2 id="confirmar-titulo" className="text-xl">
        {titulo}
      </h2>
      <p>{detalle}</p>
      <button type="button" className="boton boton-peligro w-full" onClick={confirmar}>
        {si}
      </button>
      <button type="button" className="boton w-full" data-foco onClick={volver}>
        {no}
      </button>
    </dialog>
  );
}
