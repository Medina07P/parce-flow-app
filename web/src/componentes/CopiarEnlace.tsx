import { Copy } from 'lucide-react';
import { useState } from 'react';

interface Props {
  texto: string;
  principal?: boolean;
  /** Sin ella, la de entrar. */
  ruta?: string;
}

/** Copia un enlace de la app. Si el navegador no deja, lo muestra. */
export function CopiarEnlace({ texto, principal = false, ruta = '/entrar' }: Props) {
  const [copiado, setCopiado] = useState<string | null>(null);

  async function copiar() {
    const enlace = `${window.location.origin}${ruta}`;
    try {
      await navigator.clipboard.writeText(enlace);
      setCopiado('Enlace copiado.');
    } catch {
      setCopiado(enlace);
    }
  }

  return (
    <>
      <button
        type="button"
        className={`${principal ? 'boton-principal' : 'boton'} w-full`}
        onClick={() => void copiar()}
      >
        <Copy aria-hidden size={18} />
        {texto}
      </button>
      {copiado && (
        <p role="status" className="font-bold break-all text-bien">
          {copiado}
        </p>
      )}
    </>
  );
}
