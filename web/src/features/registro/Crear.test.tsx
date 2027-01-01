import { fireEvent, screen } from '@testing-library/react';
import { useEffect } from 'react';
import { expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

vi.mock('../reserva/Turnstile', () => ({
  Turnstile: ({ alTener }: { alTener: (comprobante: string) => void }) => {
    useEffect(() => alTener('ok'), [alTener]);
    return null;
  },
}));

const NADIE = { correo: ANA.correo, es_superadmin: false, barberias: [] };
const escribir = (etiqueta: RegExp, valor: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), { target: { value: valor } });

test('crea la barbería con el enlace sugerido', async () => {
  const api = apiFalsa({
    '/v1/yo': [200, NADIE],
    '/v1/registro/enlace/el-corte': [200, { libre: true }],
    'POST /v1/registro': [201, { slug: 'el-corte' }],
  });
  montar('/crear', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Crea tu barbería' });
  escribir(/Nombre de tu barbería/, 'El Corte');
  escribir(/Tu celular/, '3001112233');
  fireEvent.click(screen.getByRole('checkbox', { name: /Acepto los/ }));
  fireEvent.click(screen.getByRole('button', { name: 'Crear y empezar la prueba' }));

  await vi.waitFor(() => {
    const envio = api.mock.calls.find(([, o]) => o?.method === 'POST');
    expect(JSON.parse(envio?.[1]?.body as string)).toEqual({
      nombre: 'El Corte',
      slug: 'el-corte',
      celular: '3001112233',
      barbero: null,
      acepta: true,
      turnstile: 'ok',
    });
  });
});

test('quien entró por error puede irse a su perfil de cliente', async () => {
  apiFalsa({ '/v1/yo': [200, NADIE] });
  montar('/crear', authFalsa(ANA));

  const enlace = await screen.findByRole('link', { name: 'Soy cliente, ir a mi perfil' });
  expect(enlace.getAttribute('href')).toBe('/mi');
});

test('sin sesión ofrece entrar o crear la cuenta', async () => {
  montar('/crear', authFalsa(null));
  await screen.findByText(/Crea tu cuenta para abrir tu barbería/);
});
