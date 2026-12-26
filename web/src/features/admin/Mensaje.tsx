import { CircleAlert } from 'lucide-react';
import type { ErrorApi } from '../../api/cliente';

const CAMPOS: Record<string, string> = {
  enlace: 'El enlace debe tener de 3 a 40 minúsculas, números o guiones, y no ser una palabra reservada.',
  nombre: 'Escribe un nombre de hasta 80 caracteres.',
  correo: 'Ese correo no es válido.',
  zona_horaria: 'Elige una zona horaria.',
  moneda: 'Elige una moneda.',
  fecha: 'Revisa la fecha del pago.',
  valor: 'Escribe el valor en números, sin decimales.',
  medio: 'Elige el medio de pago.',
  paga_hasta: 'Revisa la fecha de «paga hasta».',
};

const CODIGOS: Record<string, string> = {
  enlace_ocupado: 'Ese enlace ya está ocupado. Prueba con otro.',
  ultimo_dueno: 'Es el único dueño. Agrega otro antes de quitarlo.',
  sin_conexion: 'Sin conexión. Revisa tu internet y vuelve a intentarlo.',
  sin_permiso: 'No tienes permiso para hacer esto.',
};

export function Mensaje({ error, id }: { error: ErrorApi | null; id?: string }) {
  if (!error) return null;
  const texto =
    (error.campo && CAMPOS[error.campo]) ??
    CODIGOS[error.codigo] ??
    'No se pudo guardar. Intenta de nuevo en un momento.';
  return (
    <p id={id} role="alert" className="flex gap-2 font-medium text-peligro">
      <CircleAlert aria-hidden size={18} className="mt-1 shrink-0" />
      {texto}
    </p>
  );
}
