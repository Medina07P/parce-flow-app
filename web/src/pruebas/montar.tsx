import { render } from '@testing-library/react';
import { MemoryRouter } from 'react-router';
import { vi } from 'vitest';
import { Rutas } from '../App';
import type { Auth, UsuarioSesion } from '../sesion/auth';
import { ProveedorSesion } from '../sesion/contexto';

export const ANA: UsuarioSesion = { correo: 'ana@correo.com', verificado: true };

export function authFalsa(usuario: UsuarioSesion | null): Auth {
  return {
    observar: (alCambiar) => {
      alCambiar(usuario);
      return () => {};
    },
    entrarConGoogle: vi.fn(async () => {}),
    entrarConCorreo: vi.fn(async () => {}),
    crearCuenta: vi.fn(async () => {}),
    recuperarClave: vi.fn(async () => {}),
    reenviarVerificacion: vi.fn(async () => {}),
    actualizar: vi.fn(async () => {}),
    token: vi.fn(async () => 'token'),
    salir: vi.fn(async () => {}),
    borrarUsuario: vi.fn(async () => {}),
    fotoDeGoogle: vi.fn(() => null),
  };
}

export function montar(ruta: string | { pathname: string; state: unknown }, auth: Auth) {
  return render(
    <ProveedorSesion auth={auth}>
      <MemoryRouter initialEntries={[ruta]}>
        <Rutas />
      </MemoryRouter>
    </ProveedorSesion>,
  );
}

/** Responde cada ruta de la API con un cuerpo y un código HTTP. */
export function apiFalsa(respuestas: Record<string, [number, unknown]>) {
  const fetchFalso = vi.fn(async (url: string, opciones?: RequestInit) => {
    const [estado, cuerpo] = respuestas[`${opciones?.method ?? 'GET'} ${url}`] ??
      respuestas[url] ?? [404, { codigo: 'no_encontrada' }];
    // Un 204 no admite cuerpo.
    return new Response(estado === 204 ? null : JSON.stringify(cuerpo), { status: estado });
  });
  vi.stubGlobal('fetch', fetchFalso);
  return fetchFalso;
}
