import { BrowserRouter, Navigate, Route, Routes } from 'react-router';
import { Aviso, AvisoSinConexion } from './componentes/Estados';
import { Franja } from './componentes/Franja';
import { Entrar } from './features/acceso/Entrar';
import { Inicio } from './features/panel/Inicio';
import { Panel } from './features/panel/Panel';
import { Protegida } from './features/panel/Protegida';
import type { Auth } from './sesion/auth';
import { ProveedorSesion } from './sesion/contexto';
import { ControlTema } from './tema/ControlTema';

export function Rutas() {
  return (
    <>
      <Franja />
      <AvisoSinConexion />
      <header className="mx-auto flex max-w-md items-center justify-between p-4">
        <span className="font-titulo text-xl font-extrabold tracking-tight">
          parce<span className="text-chiva-rojo">-</span>flow
        </span>
        <ControlTema />
      </header>
      <main className="mx-auto max-w-md px-4 pb-8">
        <Routes>
          <Route path="/entrar" element={<Entrar />} />
          <Route
            path="/"
            element={
              <Protegida>
                <Inicio />
              </Protegida>
            }
          />
          <Route
            path="/b/:slug/panel"
            element={
              <Protegida>
                <Panel />
              </Protegida>
            }
          />
          <Route
            path="/admin"
            element={
              <Protegida>
                <Aviso titulo="Administración">
                  <p>El alta de barberías llega en la siguiente entrega.</p>
                </Aviso>
              </Protegida>
            }
          />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Routes>
      </main>
    </>
  );
}

export function App({ auth }: { auth: Auth }) {
  return (
    <ProveedorSesion auth={auth}>
      <BrowserRouter>
        <Rutas />
      </BrowserRouter>
    </ProveedorSesion>
  );
}
