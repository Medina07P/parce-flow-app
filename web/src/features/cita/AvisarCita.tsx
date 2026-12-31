import { Bell, BellRing } from 'lucide-react';
import { useEffect, useState } from 'react';
import {
  activarAvisos,
  avisosActivos,
  permisoBloqueado,
  quitarAvisos,
  soporte,
} from '../../api/avisos';
import { motivo } from '../../componentes/motivo';

/** El botón para recibir el recordatorio de esta cita en este celular. */
export function AvisarCita({ codigo }: { codigo: string }) {
  const [puede] = useState(soporte);
  const [activo, setActivo] = useState(() => avisosActivos(codigo));
  const [bloqueado, setBloqueado] = useState(permisoBloqueado);
  const [enviando, setEnviando] = useState(false);
  const [fallo, setFallo] = useState('');
  const [detalle, setDetalle] = useState('');

  // Si la instalan desde aquí, el icono abre esta cita y no el inicio.
  useEffect(() => {
    const enlace = document.querySelector('link[rel="manifest"]');
    if (puede === 'no' || !enlace) return;
    const antes = enlace.getAttribute('href') ?? '';
    enlace.setAttribute('href', '/manifest-cita.webmanifest');
    return () => enlace.setAttribute('href', antes);
  }, [puede]);

  async function cambiar(activar: boolean) {
    setEnviando(true);
    setFallo('');
    setDetalle('');
    try {
      if (activar) {
        setActivo(await activarAvisos(codigo));
        setBloqueado(permisoBloqueado());
      } else {
        await quitarAvisos(codigo);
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
        Para que te avisemos en iPhone, toca Compartir y luego “Agregar a inicio”. Después abre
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
            Te avisaremos antes de tu cita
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
          Avisarme antes de mi cita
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
