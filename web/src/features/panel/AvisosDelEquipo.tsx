import { Bell, BellRing } from 'lucide-react';
import { useState } from 'react';
import {
  activarAvisosEquipo,
  avisosEquipoActivos,
  permisoBloqueado,
  quitarAvisosEquipo,
  soporte,
} from '../../api/avisos';
import { motivo } from '../../componentes/motivo';
import { useSesion } from '../../sesion/contexto';

/** El botón para enterarse en este celular de las reservas y cancelaciones. */
export function AvisosDelEquipo({
  barberia,
  llamado = 'Avisarme de las reservas',
}: {
  barberia: string;
  llamado?: string;
}) {
  const { auth } = useSesion();
  const [puede] = useState(soporte);
  const [activo, setActivo] = useState(() => avisosEquipoActivos(barberia));
  const [bloqueado, setBloqueado] = useState(permisoBloqueado);
  const [enviando, setEnviando] = useState(false);
  const [fallo, setFallo] = useState('');
  const [detalle, setDetalle] = useState('');

  async function cambiar(activar: boolean) {
    setEnviando(true);
    setFallo('');
    setDetalle('');
    try {
      if (activar) {
        setActivo(await activarAvisosEquipo(barberia, () => auth.token()));
        setBloqueado(permisoBloqueado());
      } else {
        await quitarAvisosEquipo(barberia, () => auth.token());
        setActivo(false);
      }
    } catch (error) {
      setDetalle(motivo(error));
      setFallo(`No se pudo ${activar ? 'activar' : 'quitar'}. Intenta de nuevo.`);
    } finally {
      setEnviando(false);
    }
  }

  if (puede === 'no') return null;
  if (puede === 'instalar')
    return (
      <p className="text-center text-sm text-suave">
        Para recibir avisos en iPhone, toca Compartir y luego “Agregar a inicio”. Después abre
        parce-flow desde el icono.
      </p>
    );
  if (bloqueado)
    return (
      <p className="text-center text-sm text-suave">
        Las notificaciones están bloqueadas. Actívalas en los ajustes de tu navegador para este
        sitio.
      </p>
    );
  return (
    <div className="flex flex-col gap-2">
      {activo ? (
        <div className="flex items-center justify-between gap-3 rounded-2xl border-2 border-borde bg-superficie px-4 py-2">
          <p className="flex items-center gap-2 font-bold">
            <BellRing aria-hidden size={18} />
            Recibes avisos en este celular
          </p>
          <button
            type="button"
            className="min-h-11 cursor-pointer font-bold text-acento"
            disabled={enviando}
            onClick={() => void cambiar(false)}
          >
            Quitar
          </button>
        </div>
      ) : (
        <button
          type="button"
          className="boton w-full"
          disabled={enviando}
          onClick={() => void cambiar(true)}
        >
          <Bell aria-hidden size={18} />
          {llamado}
        </button>
      )}
      <p role="alert" className="text-center font-bold text-alerta empty:hidden">
        {fallo}
        {detalle && (
          <span className="block text-sm font-normal break-words text-suave">Detalle: {detalle}</span>
        )}
      </p>
    </div>
  );
}
