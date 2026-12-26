import { CircleAlert, Lock, WifiOff } from 'lucide-react';
import { useSyncExternalStore, type ReactNode } from 'react';

export function Cargando() {
  return (
    <div role="status" aria-label="Cargando" className="animate-pulse space-y-3">
      <div className="h-6 w-2/3 rounded bg-borde" />
      <div className="h-16 rounded-lg bg-borde" />
      <div className="h-16 rounded-lg bg-borde" />
    </div>
  );
}

export function Aviso({
  titulo,
  children,
  bloqueado = false,
}: {
  titulo: string;
  children: ReactNode;
  bloqueado?: boolean;
}) {
  const Icono = bloqueado ? Lock : CircleAlert;
  return (
    <section className="space-y-3 rounded-2xl border-2 border-borde bg-superficie p-4">
      <h1 className="flex items-center gap-2 text-2xl">
        <Icono aria-hidden size={20} />
        {titulo}
      </h1>
      {children}
    </section>
  );
}

const MENSAJES: Record<string, [string, string]> = {
  barberia_suspendida: [
    'Barbería suspendida',
    'El acceso está bloqueado. Escribe a parce-flow para reactivarla.',
  ],
  no_encontrada: ['Sin permiso', 'No tienes acceso a esta barbería. Pide una invitación al dueño.'],
  sin_permiso: ['Sin permiso', 'Esta parte es solo para la administración de parce-flow.'],
  sin_conexion: ['Sin conexión', 'Revisa tu internet y vuelve a intentarlo.'],
};

export function AvisoError({ codigo, reintentar }: { codigo: string; reintentar: () => void }) {
  const [titulo, detalle] = MENSAJES[codigo] ?? [
    'Algo falló',
    'El servicio no está disponible. Intenta de nuevo en un momento.',
  ];
  const bloqueado = ['barberia_suspendida', 'no_encontrada', 'sin_permiso'].includes(codigo);
  return (
    <Aviso titulo={titulo} bloqueado={bloqueado}>
      <p>{detalle}</p>
      {!bloqueado && (
        <button type="button" className="boton" onClick={reintentar}>
          Reintentar
        </button>
      )}
    </Aviso>
  );
}

function suscribir(alCambiar: () => void) {
  window.addEventListener('online', alCambiar);
  window.addEventListener('offline', alCambiar);
  return () => {
    window.removeEventListener('online', alCambiar);
    window.removeEventListener('offline', alCambiar);
  };
}

export function AvisoSinConexion() {
  const conectado = useSyncExternalStore(suscribir, () => navigator.onLine);
  if (conectado) return null;
  return (
    <p role="status" className="flex items-center gap-2 bg-superficie p-3 text-alerta">
      <WifiOff aria-hidden size={18} />
      Sin conexión. Lo que escribiste se conserva.
    </p>
  );
}
