import { Copy } from 'lucide-react';
import { useState } from 'react';

/** Copia el enlace para entrar. Si el navegador no deja, lo muestra. */
export function CopiarEnlace({ texto, principal = false }: { texto: string; principal?: boolean }) {
  const [copiado, setCopiado] = useState<string | null>(null);

  async function copiar() {
    const enlace = `${window.location.origin}/entrar`;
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
