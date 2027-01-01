import { BellRing } from 'lucide-react';
import { useEffect, useState } from 'react';
import {
  guardarVolver,
  soporte,
  verVolver,
  volverEnEsteCelular,
  type Volver,
} from '../../api/avisos';

/** La autorización para que la barbería le recuerde volver (spec 18, §3). */
export function RecordarVolver({ codigo }: { codigo: string }) {
  const [estado, setEstado] = useState<Volver | null>(null);
  const [puede] = useState(soporte);
  const [aqui, setAqui] = useState(() => volverEnEsteCelular(codigo));
  const [enviando, setEnviando] = useState(false);
  const [fallo, setFallo] = useState('');

  useEffect(() => {
    let vivo = true;
    // Sin respuesta no se ofrece: la cita se sigue viendo igual.
    verVolver(codigo).then((v) => vivo && setEstado(v), () => {});
    return () => {
      vivo = false;
    };
  }, [codigo]);

  if (!estado?.ofrece) return null;

  async function guardar(activo: boolean, semanas: number | null, notificar: boolean) {
    setEnviando(true);
    setFallo('');
    try {
      await guardarVolver(codigo, activo, semanas, notificar);
      setEstado({ ofrece: true, activo, semanas });
      setAqui(volverEnEsteCelular(codigo));
    } catch {
      setFallo('No se pudo guardar. Intenta de nuevo.');
    } finally {
      setEnviando(false);
    }
  }

  const { activo, semanas } = estado;
  return (
    <div className="flex flex-col gap-2">
      <label className="flex min-h-11 cursor-pointer items-start gap-3">
        <input
          type="checkbox"
          className="mt-0.5 size-6 shrink-0 accent-acento"
          checked={activo}
          disabled={enviando}
          onChange={(e) => void guardar(e.target.checked, semanas, e.target.checked && puede === 'si')}
        />
        <span>
          Avísame cuando me toque volver
          <span className="block text-sm text-suave">
            La barbería puede escribirte por notificación o WhatsApp.
          </span>
        </span>
      </label>
      {activo && (
        <label className="block font-bold">
          Cada cuánto
          <select
            className="campo mt-1"
            value={semanas ?? ''}
            disabled={enviando}
            onChange={(e) => void guardar(true, e.target.value ? Number(e.target.value) : null, false)}
          >
            <option value="">Automático</option>
            {[1, 2, 3, 4, 5, 6, 7, 8].map((n) => (
              <option key={n} value={n}>
                Cada {n} {n === 1 ? 'semana' : 'semanas'}
              </option>
            ))}
          </select>
        </label>
      )}
      {activo && !aqui && puede === 'si' && (
        <button
          type="button"
          className="boton w-full"
          disabled={enviando}
          onClick={() => void guardar(true, semanas, true)}
        >
          <BellRing aria-hidden size={18} />
          Recibirlo como notificación
        </button>
      )}
      {activo && puede === 'instalar' && (
        <p className="text-sm text-suave">
          Para recibirlo en iPhone, agrega parce-flow a la pantalla de inicio.
        </p>
      )}
      <p role="alert" className="text-center font-bold text-alerta empty:hidden">
        {fallo}
      </p>
    </div>
  );
}
