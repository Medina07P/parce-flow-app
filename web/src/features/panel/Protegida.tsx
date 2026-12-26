import { LogOut } from 'lucide-react';
import type { ReactNode } from 'react';
import { Navigate } from 'react-router';
import { Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';

export function Protegida({ children }: { children: ReactNode }) {
  const { auth, usuario } = useSesion();
  if (usuario === undefined) return <Cargando />;
  if (!usuario?.verificado) return <Navigate to="/entrar" replace />;
  return (
    <>
      {children}
      <button type="button" data-salir className="boton mt-6" onClick={() => void auth.salir()}>
        <LogOut aria-hidden size={18} />
        Salir
      </button>
    </>
  );
}
