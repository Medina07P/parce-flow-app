import { LogOut } from 'lucide-react';
import { useEffect, useState, type ReactNode } from 'react';
import { Navigate } from 'react-router';
import { olvidarAvisosEquipo } from '../../api/avisos';
import { Confirmar } from '../../componentes/Confirmar';
import { Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';
import { borrarDatos } from '../../sinConexion/almacen';
import { useCola } from '../../sinConexion/cola';
import { useSincronizar } from '../../sinConexion/useSincronizar';

export function Protegida({ children }: { children: ReactNode }) {
  const { auth, usuario } = useSesion();
  useSincronizar();
  const pendientes = useCola().length;
  const [preguntando, setPreguntando] = useState(false);
  const [saliendo, setSaliendo] = useState(false);
  useEffect(() => {
    // Solo compilada: en desarrollo no existe la lista y estorbaría la recarga.
    if (import.meta.env.PROD) void navigator.serviceWorker?.register('/avisos-sw.js');
  }, []);
  if (usuario === undefined) return <Cargando />;
  if (!usuario?.verificado) return <Navigate to="/entrar" replace />;
  // Este celular deja de recibir los avisos y olvida la agenda antes de cerrar la sesión.
  const salir = () => {
    setPreguntando(false);
    setSaliendo(true);
    void olvidarAvisosEquipo(() => auth.token())
      .finally(() => {
        borrarDatos();
        return auth.salir();
      })
      // Si no se pudo cerrar la sesión, el botón vuelve a servir.
      .finally(() => setSaliendo(false));
  };
  return (
    <>
      {children}
      <button
        type="button"
        data-salir
        className="boton mt-6"
        disabled={saliendo}
        onClick={() => (pendientes ? setPreguntando(true) : salir())}
      >
        <LogOut aria-hidden size={18} />
        {saliendo ? 'Saliendo…' : 'Salir'}
      </button>
      {preguntando && (
        <Confirmar
          titulo="Hay cambios sin subir"
          detalle={
            pendientes === 1
              ? 'Si sales ahora se pierde 1 cambio.'
              : `Si sales ahora se pierden ${pendientes} cambios.`
          }
          si={pendientes === 1 ? 'Salir y perderlo' : 'Salir y perderlos'}
          no="Quedarme"
          confirmar={salir}
          volver={() => setPreguntando(false)}
        />
      )}
    </>
  );
}
