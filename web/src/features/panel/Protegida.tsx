import { LogOut } from 'lucide-react';
import type { ReactNode } from 'react';
import { Navigate } from 'react-router';
import { olvidarAvisosEquipo } from '../../api/avisos';
import { Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';
import { useSincronizar } from '../../sinConexion/useSincronizar';

export function Protegida({ children }: { children: ReactNode }) {
  const { auth, usuario } = useSesion();
  useSincronizar();
  if (usuario === undefined) return <Cargando />;
  if (!usuario?.verificado) return <Navigate to="/entrar" replace />;
  return (
    <>
      {children}
      <button
        type="button"
        data-salir
        className="boton mt-6"
        // Este celular deja de recibir los avisos antes de cerrar la sesión.
        onClick={() => void olvidarAvisosEquipo(() => auth.token()).finally(() => auth.salir())}
      >
        <LogOut aria-hidden size={18} />
        Salir
      </button>
    </>
  );
}
