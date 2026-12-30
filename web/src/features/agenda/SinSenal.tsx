import { RefreshCw } from 'lucide-react';

export function SinSenal({ actualizar }: { actualizar: () => void }) {
  return (
    <div role="status" className="tarjeta space-y-2 p-4">
      <p>No se está actualizando sola.</p>
      <button type="button" className="boton w-full" onClick={actualizar}>
        <RefreshCw aria-hidden size={18} />
        Actualizar
      </button>
    </div>
  );
}
