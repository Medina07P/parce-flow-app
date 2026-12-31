import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERIA = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'barbero' };
const BARBEROS = '/v1/barberias/1/barberos';
const MIO = {
  id: 'b1',
  nombre: 'Juan',
  identificador: 'juan',
  color: 0,
  descripcion: '',
  especialidades: ['Barba'],
  instagram: null,
  tiktok: null,
  youtube: null,
  facebook: null,
  foto: null,
  activo: true,
  servicios: [],
  acceso: null,
  es_mio: true,
  horario: [],
};

test('guarda especialidades y redes, y muestra la dirección de la página', async () => {
  const falsa = apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, estado: 'al_dia', moneda: 'COP' }],
    [BARBEROS]: [200, [MIO]],
    [`PATCH ${BARBEROS}/b1/perfil`]: [200, MIO],
  });
  montar('/b/el-corte/perfil', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Mi perfil' });
  expect(screen.getByText(/\/b\/el-corte\/con\/juan$/)).toBeTruthy();
  fireEvent.click(screen.getByRole('button', { name: 'Degradado' }));
  fireEvent.change(screen.getByLabelText('Otra'), { target: { value: 'barba' } });
  fireEvent.click(screen.getByRole('button', { name: 'Agregar' }));
  fireEvent.change(screen.getByLabelText('Instagram'), {
    target: { value: 'https://instagram.com/juan' },
  });
  fireEvent.click(screen.getByRole('button', { name: 'Guardar perfil' }));

  await waitFor(() => expect(screen.getByText('Perfil guardado.')).toBeTruthy());
  const [, opciones] = falsa.mock.calls.find(([, o]) => o?.method === 'PATCH')!;
  expect(JSON.parse(opciones!.body as string)).toEqual({
    descripcion: '',
    especialidades: ['Barba', 'Degradado'],
    instagram: 'https://instagram.com/juan',
    tiktok: null,
    youtube: null,
    facebook: null,
  });
});

const montarMio = (guardar: [number, unknown]) => {
  apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [BARBERIA] }],
    '/v1/barberias/1': [200, { ...BARBERIA, estado: 'al_dia', moneda: 'COP' }],
    [BARBEROS]: [200, [MIO]],
    [`PATCH ${BARBEROS}/b1/perfil`]: guardar,
  });
  montar('/b/el-corte/perfil', authFalsa(ANA));
};

test('la confirmación flota sobre el menú, a la vista desde cualquier altura', async () => {
  montarMio([200, MIO]);
  fireEvent.click(await screen.findByRole('button', { name: 'Guardar perfil' }));

  const aviso = await screen.findByText('Perfil guardado.');
  expect(aviso.closest('[role="status"]')!.classList.contains('fixed')).toBe(true);
});

test('si no se puede guardar, el motivo sale junto al botón', async () => {
  montarMio([422, { codigo: 'datos_no_validos', campo: 'instagram' }]);
  const guardar = await screen.findByRole('button', { name: 'Guardar perfil' });
  fireEvent.click(guardar);

  const motivo = await screen.findByRole('alert');
  expect(guardar.closest('form')!.contains(motivo)).toBe(true);
});
