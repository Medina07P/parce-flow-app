import { screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const BARBERO = {
  id: 'b1',
  identificador: 'santi',
  nombre: 'Santi',
  descripcion: '',
  especialidades: [],
  instagram: null,
  tiktok: null,
  youtube: null,
  facebook: null,
  color: 'azul',
  activo: true,
  es_mio: true,
  foto_url: null,
  servicios: [],
  horario: [],
};

const AJUSTES = {
  nombre: 'El Corte',
  whatsapp: null,
  intervalo_min: 30,
  confirma_sola: true,
  plazo_cancelacion_h: 2,
  anticipacion_min: 60,
};

function api(rol: 'dueno' | 'barbero') {
  const barberia = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol };
  apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [barberia] }],
    '/v1/barberias/1': [200, { ...barberia, estado: 'activa' }],
    '/v1/barberias/1/servicios': [200, []],
    '/v1/barberias/1/barberos': [200, [BARBERO]],
    '/v1/barberias/1/permisos': [200, []],
    '/v1/barberias/1/ajustes': [200, AJUSTES],
  });
}

test.each([
  ['dueno', 'ajustes', 'Ajustes'],
  ['dueno', 'servicios', 'Servicios'],
  ['dueno', 'barberos', 'Barberos'],
  ['dueno', 'permisos', 'Permisos'],
  ['barbero', 'servicios', 'Servicios'],
  ['barbero', 'permisos', 'Mis permisos'],
  ['barbero', 'horario', 'Mi horario'],
  ['barbero', 'perfil', 'Mi perfil'],
] as const)('el %s vuelve de %s a las opciones de «Más»', async (rol, ruta, titulo) => {
  api(rol);
  montar(`/b/el-corte/${ruta}`, authFalsa(ANA));

  await screen.findByRole('heading', { level: 1, name: titulo });
  // El menú de abajo también tiene «Más»: aquí importa el enlace de volver.
  const volver = screen.getAllByRole('link', { name: 'Más' }).find((e) => !e.closest('nav'));
  expect(volver?.getAttribute('href')).toBe('/b/el-corte/mas');
});
