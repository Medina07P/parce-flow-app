import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { PremioDeCita } from './PremioDeCita';

const CON_PREMIO = {
  activo: true,
  sellos: 0,
  cortes: 6,
  premio: 100,
  aplicado: null,
  participa: true,
};

test('avisa que tiene premio y lo aplica', async () => {
  const fetchFalso = apiFalsa({
    '/v1/barberias/1/citas/c1/fidelidad': [200, CON_PREMIO],
    'POST /v1/barberias/1/citas/c1/premio': [200, CON_PREMIO],
  });
  const cambiada = vi.fn();
  render(
    <ProveedorSesion auth={authFalsa(ANA)}>
      <PremioDeCita barberia="1" cita="c1" moneda="COP" cambiada={cambiada} />
    </ProveedorSesion>,
  );

  await screen.findByText('Tiene premio: gratis');
  fireEvent.click(screen.getByRole('button', { name: 'Aplicar premio' }));
  await waitFor(() => expect(cambiada).toHaveBeenCalled());
  expect(fetchFalso.mock.calls.some(([, o]) => o?.method === 'POST')).toBe(true);
});

test('al completar la tarjeta ofrece avisar por WhatsApp', async () => {
  apiFalsa({
    '/v1/barberias/1/citas/c1/fidelidad': [200, { ...CON_PREMIO, premio: null, ganado: 100 }],
  });
  render(
    <ProveedorSesion auth={authFalsa(ANA)}>
      <PremioDeCita
        barberia="1"
        cita="c1"
        moneda="COP"
        cambiada={vi.fn()}
        avisar={(p) => `https://wa.me/573000000000?text=${p}`}
      />
    </ProveedorSesion>,
  );
  await screen.findByText('Completó la tarjeta: ganó gratis');
  const enlace = screen.getByRole('link', { name: 'Avisar por WhatsApp' });
  expect(enlace.getAttribute('href')).toContain('text=100');
});

test('ofrece el descuento de cumpleaños y lo aplica', async () => {
  const cumple = { descuento: 20, texto: null, aplicado: false, valor: null };
  const fetchFalso = apiFalsa({
    '/v1/barberias/1/citas/c1/fidelidad': [200, { ...CON_PREMIO, premio: null, cumple }],
    'POST /v1/barberias/1/citas/c1/cortesia': [200, { ...CON_PREMIO, cumple }],
  });
  render(
    <ProveedorSesion auth={authFalsa(ANA)}>
      <PremioDeCita barberia="1" cita="c1" moneda="COP" cambiada={vi.fn()} />
    </ProveedorSesion>,
  );
  await screen.findByText('Cumple esta semana');
  fireEvent.click(screen.getByRole('button', { name: 'Aplicar cumpleaños' }));
  await waitFor(() =>
    expect(fetchFalso.mock.calls.some(([u]) => String(u).endsWith('/cortesia'))).toBe(true),
  );
});
