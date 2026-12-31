import { fireEvent, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const LEO = { correo: 'leo@b.co', verificado: false };
const corte = (cambios: Record<string, unknown> = {}) => ({
  nota: '',
  mostrar: true,
  perfil: null,
  fotos: [],
  ...cambios,
});

function rutas(dato: unknown): Record<string, [number, unknown]> {
  return {
    'GET /v1/mi/cuenta': [200, { nombre: 'Leo', celular: null }],
    'GET /v1/mi/citas?pagina=0': [200, { proximas: [], historial: [], hay_mas: false }],
    'GET /v1/mi/barberias': [200, []],
    'GET /v1/mi/corte': [200, dato],
    'PUT /v1/mi/corte': [200, dato],
  };
}

describe('mi corte', () => {
  it('guarda la nota y el interruptor', async () => {
    const fetch = apiFalsa(rutas(corte()));
    montar('/mi', authFalsa(LEO));
    fireEvent.change(await screen.findByLabelText('Cómo te gusta'), {
      target: { value: 'Bajo a los lados' },
    });
    expect(screen.getByText('No escribas datos de salud.')).toBeTruthy();
    fireEvent.click(screen.getByRole('switch', { name: /Mostrar a mi barbería/ }));
    fireEvent.click(screen.getByRole('button', { name: 'Guardar mi corte' }));
    await waitFor(() => expect(screen.getByText('Guardado.')).toBeTruthy());
    const envio = fetch.mock.calls.find(([, o]) => o?.method === 'PUT');
    expect(JSON.parse(String(envio?.[1]?.body))).toEqual({
      nota: 'Bajo a los lados',
      mostrar: false,
    });
  });

  it('con tres fotos no ofrece otra y deja quitar', async () => {
    const respuestas = rutas(corte({ fotos: ['a', 'b', 'c'] }));
    respuestas['DELETE /v1/mi/fotos/a'] = [200, corte({ fotos: ['b', 'c'] })];
    apiFalsa(respuestas);
    montar('/mi', authFalsa(LEO));
    expect(await screen.findByText(/quita una para poner otra/i)).toBeTruthy();
    expect(screen.queryByText('Agregar foto')).toBeNull();
    fireEvent.click(screen.getByRole('button', { name: 'Quitar foto 1' }));
    await waitFor(() => expect(screen.getByText('Agregar foto')).toBeTruthy());
  });

  it('ofrece la foto de Google sin ponerla sola', async () => {
    const fetch = apiFalsa(rutas(corte()));
    const auth = authFalsa(LEO);
    auth.fotoDeGoogle = vi.fn(() => 'https://lh3.googleusercontent.com/a/x');
    montar('/mi', auth);
    expect(await screen.findByRole('button', { name: 'Usar mi foto de Google' })).toBeTruthy();
    expect(fetch.mock.calls.some(([, o]) => o?.method === 'POST')).toBe(false);
  });

  it('pide la foto de Google sin decir desde dónde', async () => {
    const fetch = apiFalsa(rutas(corte()));
    const auth = authFalsa(LEO);
    auth.fotoDeGoogle = vi.fn(() => 'https://lh3.googleusercontent.com/a/x');
    montar('/mi', auth);
    fireEvent.click(await screen.findByRole('button', { name: 'Usar mi foto de Google' }));
    expect(await screen.findByText('No se pudo traer tu foto de Google.')).toBeTruthy();
    expect(fetch.mock.calls.find(([u]) => String(u).includes('lh3'))?.[1]).toEqual({
      referrerPolicy: 'no-referrer',
    });
  });
});
