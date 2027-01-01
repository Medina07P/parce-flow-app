import { BrowserRouter, Outlet, Route, Routes } from 'react-router';
import { AvisoSinConexion } from './componentes/Estados';
import { LimiteDeErrores } from './componentes/LimiteDeErrores';
import { Logo } from './componentes/Logo';
import { NoEncontrada } from './componentes/NoEncontrada';
import { PieDeMarca } from './componentes/PieDeMarca';
import { Entrar } from './features/acceso/Entrar';
import { Crear } from './features/registro/Crear';
import { Detalle } from './features/admin/Detalle';
import { Lista } from './features/admin/Lista';
import { Ajustes } from './features/ajustes/Ajustes';
import { AjustesCaja } from './features/caja/AjustesCaja';
import { Caja } from './features/caja/Caja';
import { MiCaja } from './features/caja/MiCaja';
import { Fidelidad } from './features/fidelidad/Fidelidad';
import { PorInvitar } from './features/invitar/PorInvitar';
import { MiPagina } from './features/pagina/MiPagina';
import { FormServicio } from './features/catalogo/FormServicio';
import { Servicios } from './features/catalogo/Servicios';
import { Calificaciones } from './features/calificaciones/Calificaciones';
import { Cita } from './features/cita/Cita';
import { Clientes } from './features/clientes/Clientes';
import { Ficha as FichaCliente } from './features/clientes/Ficha';
import { Barberos } from './features/equipo/Barberos';
import { Ficha } from './features/equipo/Ficha';
import { NuevoBarbero } from './features/equipo/NuevoBarbero';
import { Perfil } from './features/equipo/Perfil';
import { Nueva } from './features/admin/Nueva';
import { Dia } from './features/horario/Dia';
import { Horario, MiHorario } from './features/horario/Horario';
import { CitasPermiso } from './features/permisos/CitasPermiso';
import { FormPermiso } from './features/permisos/FormPermiso';
import { Permiso } from './features/permisos/Permiso';
import { Permisos } from './features/permisos/Permisos';
import { Agenda } from './features/agenda/Agenda';
import { NuevaCita, ReprogramarCita } from './features/agenda/FormCita';
import { Solicitudes } from './features/agenda/Solicitudes';
import { Inicio } from './features/panel/Inicio';
import { Portafolio } from './features/portafolio/Portafolio';
import { Panel } from './features/panel/Panel';
import { Guardar } from './features/mi/Guardar';
import { MiPerfil } from './features/mi/MiPerfil';
import { PaginaBarbero } from './features/barbero/PaginaBarbero';
import { Protegida } from './features/panel/Protegida';
import { Terminos } from './features/legal/Terminos';
import { Presentacion } from './features/presentacion/Presentacion';
import { Privacidad } from './features/reserva/Privacidad';
import { Reservar } from './features/reserva/Reservar';
import type { Auth } from './sesion/auth';
import { ProveedorSesion, useSesion } from './sesion/contexto';
import { ControlTema } from './tema/ControlTema';
import { AvisoInstalar, IconoInstalar } from './instalar/BotonInstalar';
import { Abrir } from './instalar/pagina';

/** El encabezado con la marca, para todo lo que no es la página de reservas. */
function ConMarca() {
  return (
    <div className="group/marco">
      <header className="mx-auto flex max-w-md flex-wrap items-center justify-between gap-2 p-4 min-[900px]:group-has-data-ancha/marco:max-w-6xl">
        <Logo />
        <span className="ml-auto flex items-center gap-2">
          <IconoInstalar />
          <ControlTema />
        </span>
      </header>
      {/* La agenda pide más ancho y el menú del panel, espacio abajo. Con menú, «Salir» está solo
          en «Más». */}
      <main className="mx-auto max-w-md px-4 pb-8 has-data-agenda:*:data-salir:hidden has-data-menu:not-has-data-mas:*:data-salir:hidden has-data-menu:pb-[calc(6rem+env(safe-area-inset-bottom))] min-[900px]:has-data-ancha:max-w-6xl">
        <Outlet />
      </main>
    </div>
  );
}

/** Las páginas del cliente: arriba la marca de la barbería, al pie la de parce-flow. */
function DeCliente() {
  return (
    <>
      <Outlet />
      <PieDeMarca />
    </>
  );
}

/** Sin sesión, la presentación; con ella, el panel. */
function Raiz() {
  if (useSesion().usuario === null) return <Presentacion />;
  return (
    <Protegida>
      <Inicio />
    </Protegida>
  );
}

export function Rutas() {
  return (
    <>
      <AvisoSinConexion />
      <AvisoInstalar />
      <LimiteDeErrores>
        <Routes>
          <Route path="/abrir" element={<Abrir />} />
          <Route element={<DeCliente />}>
            <Route path="/b/:slug" element={<Reservar />} />
            <Route path="/b/:slug/con/:barbero" element={<PaginaBarbero />} />
            <Route path="/c" element={<Cita />} />
            <Route path="/privacidad" element={<Privacidad />} />
            <Route path="/terminos" element={<Terminos />} />
          </Route>
          <Route element={<ConMarca />}>
            <Route path="/entrar" element={<Entrar />} />
            <Route path="/crear" element={<Crear />} />
            <Route path="/mi" element={<MiPerfil />} />
            <Route path="/mi/guardar" element={<Guardar />} />
            <Route path="/" element={<Raiz />} />
            <Route
              path="/b/:slug/panel"
              element={
                <Protegida>
                  <Agenda />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/citas/nueva"
              element={
                <Protegida>
                  <NuevaCita />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/citas/:cid"
              element={
                <Protegida>
                  <ReprogramarCita />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/solicitudes"
              element={
                <Protegida>
                  <Solicitudes />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/mas"
              element={
                <Protegida>
                  <Panel />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/servicios"
              element={
                <Protegida>
                  <Servicios />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/servicios/nuevo"
              element={
                <Protegida>
                  <FormServicio />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/servicios/:sid"
              element={
                <Protegida>
                  <FormServicio />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/caja"
              element={
                <Protegida>
                  <Caja />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/caja/ajustes"
              element={
                <Protegida>
                  <AjustesCaja />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/mi-caja"
              element={
                <Protegida>
                  <MiCaja />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/fidelidad"
              element={
                <Protegida>
                  <Fidelidad />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/invitar"
              element={
                <Protegida>
                  <PorInvitar />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/ajustes"
              element={
                <Protegida>
                  <Ajustes />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/mi-pagina"
              element={
                <Protegida>
                  <MiPagina />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/barberos"
              element={
                <Protegida>
                  <Barberos />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/barberos/nuevo"
              element={
                <Protegida>
                  <NuevoBarbero />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/barberos/:bid"
              element={
                <Protegida>
                  <Ficha />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/barberos/:bid/perfil/portafolio"
              element={
                <Protegida>
                  <Portafolio />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/barberos/:bid/perfil"
              element={
                <Protegida>
                  <Perfil />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/barberos/:bid/horario"
              element={
                <Protegida>
                  <Horario />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/barberos/:bid/horario/:dia"
              element={
                <Protegida>
                  <Dia />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/horario"
              element={
                <Protegida>
                  <MiHorario />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/permisos"
              element={
                <Protegida>
                  <Permisos />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/permisos/nuevo"
              element={
                <Protegida>
                  <FormPermiso />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/permisos/:pid"
              element={
                <Protegida>
                  <Permiso />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/permisos/:pid/citas"
              element={
                <Protegida>
                  <CitasPermiso />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/calificaciones"
              element={
                <Protegida>
                  <Calificaciones />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/clientes"
              element={
                <Protegida>
                  <Clientes />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/clientes/:clid"
              element={
                <Protegida>
                  <FichaCliente />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/perfil/portafolio"
              element={
                <Protegida>
                  <Portafolio />
                </Protegida>
              }
            />
            <Route
              path="/b/:slug/perfil"
              element={
                <Protegida>
                  <Perfil />
                </Protegida>
              }
            />
            <Route
              path="/admin"
              element={
                <Protegida>
                  <Lista />
                </Protegida>
              }
            />
            <Route
              path="/admin/barberias/nueva"
              element={
                <Protegida>
                  <Nueva />
                </Protegida>
              }
            />
            <Route
              path="/admin/barberias/:id"
              element={
                <Protegida>
                  <Detalle />
                </Protegida>
              }
            />
            <Route path="*" element={<NoEncontrada />} />
          </Route>
        </Routes>
      </LimiteDeErrores>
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
