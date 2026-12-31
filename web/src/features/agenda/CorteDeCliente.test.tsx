import { render, screen, waitFor } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { apiFalsa, authFalsa } from '../../pruebas/montar';
import { ProveedorSesion } from '../../sesion/contexto';
import { CorteDeCliente } from './CorteDeCliente';

const montarlo = () =>
  render(
    <ProveedorSesion auth={authFalsa({ correo: 'a@b.co', verificado: true })}>
      <CorteDeCliente barberia="1" cita="c1" />
    </ProveedorSesion>,
  );

describe('lo del cliente en la cita', () => {
  it('muestra la nota', async () => {
    apiFalsa({
      '/v1/barberias/1/citas/c1/corte': [
        200,
        { nota: 'Bajo', mostrar: true, perfil: null, fotos: [] },
      ],
    });
    montarlo();
    expect(await screen.findByText('Bajo')).toBeTruthy();
  });

  it('sin nada que mostrar no ocupa sitio', async () => {
    const fetch = apiFalsa({});
    const { container } = montarlo();
    await waitFor(() => expect(fetch).toHaveBeenCalled());
    expect(container.textContent).toBe('');
  });
});
