import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BASE = '/v1/publico/barberias/el-corte';
const JUAN = {
  id: 'b1',
  nombre: 'Juan',
  identificador: 'juan',
  color: 0,
  descripcion: 'Degradados.',
  especialidades: ['Barba'],
  instagram: 'https://instagram.com/juan',
  tiktok: null,
  youtube: null,
  facebook: null,
  foto: null,
  servicios: ['s1'],
};
const PORTADA = {
  nombre: 'El Corte',
  whatsapp: null,
  moneda: 'COP',
  hoy: '2026-12-30',
  recibe_reservas: true,
  servicios: [{ id: 's1', nombre: 'Corte', duracion_min: 30, precio: 20000 }],
  barberos: [JUAN],
};

test('muestra el perfil y lleva a reservar con él', async () => {
  apiFalsa({ [BASE]: [200, PORTADA] });
  montar('/b/el-corte/con/juan', authFalsa(null));

  await screen.findByRole('heading', { name: 'Juan' });
  expect(screen.getByText('Barba')).toBeTruthy();
  const instagram = screen.getByRole('link', { name: 'Instagram' });
  expect(instagram.getAttribute('href')).toBe('https://instagram.com/juan');
  expect(instagram.getAttribute('rel')).toContain('noopener');
  expect(screen.queryByRole('link', { name: 'TikTok' })).toBeNull();
  const reservar = screen.getByRole('link', { name: 'Reservar con Juan' });
  expect(reservar.getAttribute('href')).toBe('/b/el-corte?barbero=juan');
});

test.each([
  ['un barbero que no está', '/b/el-corte/con/nadie', PORTADA],
  ['una barbería que no recibe', '/b/el-corte/con/juan', { ...PORTADA, recibe_reservas: false }],
])('no muestra nada de %s', async (_, ruta, portada) => {
  apiFalsa({ [BASE]: [200, portada] });
  montar(ruta, authFalsa(null));

  await screen.findByRole('heading', { name: 'Esta página no está disponible' });
  expect(screen.queryByText('Degradados.')).toBeNull();
});
