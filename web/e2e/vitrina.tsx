import { createRoot } from 'react-dom/client';
import { MemoryRouter } from 'react-router';
import { Rutas } from '../src/App';
import '../src/index.css';
import type { Auth } from '../src/sesion/auth';
import { ProveedorSesion } from '../src/sesion/contexto';

// La app con una sesión de mentira, para revisar las pantallas del panel sin Firebase.
const parametros = new URLSearchParams(location.search);
const usuario = parametros.has('sin-sesion')
  ? null
  : { correo: 'maximiliano.buenaventura@correo-muy-largo.com', verificado: true };
const nada = async () => {};
const auth: Auth = {
  observar: (alCambiar) => {
    alCambiar(usuario);
    return () => {};
  },
  entrarConGoogle: nada,
  entrarConCorreo: nada,
  crearCuenta: nada,
  recuperarClave: nada,
  reenviarVerificacion: nada,
  actualizar: nada,
  token: async () => 'vitrina',
  salir: nada,
  borrarUsuario: async () => {},
  fotoDeGoogle: () => null,
};

createRoot(document.getElementById('raiz')!).render(
  <ProveedorSesion auth={auth}>
    <MemoryRouter initialEntries={[parametros.get('ruta') ?? '/']}>
      <Rutas />
    </MemoryRouter>
  </ProveedorSesion>,
);
