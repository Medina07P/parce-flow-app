import { createContext, useContext, useEffect, useState, type ReactNode } from 'react';
import { asegurarDueno } from '../sinConexion/almacen';
import type { Auth, UsuarioSesion } from './auth';

interface Sesion {
  auth: Auth;
  /** `undefined` mientras se comprueba; `null` sin sesión. */
  usuario: UsuarioSesion | null | undefined;
}

const Contexto = createContext<Sesion | null>(null);

export function ProveedorSesion({ auth, children }: { auth: Auth; children: ReactNode }) {
  const [usuario, setUsuario] = useState<UsuarioSesion | null>();
  useEffect(
    () =>
      auth.observar((nuevo) => {
        if (nuevo) asegurarDueno(nuevo.correo);
        setUsuario(nuevo);
      }),
    [auth],
  );
  return <Contexto value={{ auth, usuario }}>{children}</Contexto>;
}

export function useSesion(): Sesion {
  const sesion = useContext(Contexto);
  if (!sesion) throw new Error('falta ProveedorSesion');
  return sesion;
}
