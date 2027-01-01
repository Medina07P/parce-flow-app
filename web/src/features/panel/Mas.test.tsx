import { screen, within } from '@testing-library/react';
import { expect, test } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const CORTE = { id: '1', slug: 'el-corte', nombre: 'El Corte', rol: 'dueno' };
const JORNADA = { dia: 0, entrada: '09:00', salida: '19:00' };
const SANTI = { id: 'b1', nombre: 'Santi', activo: true, es_mio: false, horario: [JORNADA], servicios: ['s1'] };
const DIA = {
  fecha: '2026-12-30',
  hoy: '2026-12-30',
  ahora: '10:00',
  rol: 'dueno',
  permisos: { confirmar: true, ver_celular: true, agendar: true },
  barberos: [
    { id: 'b1', nombre: 'Santi', color: 0, turnos: [{ desde: '09:00', hasta: '19:00' }], permisos: [] },
  ],
  citas: [{ id: 'c1', barbero_id: 'b1', hora: '11:00', estado: 'confirmada', nombre: 'Mateo', servicio: 'Degradado' }],
  resumen: { citas: 9, por_confirmar: 2, atendidas: 3, ingresos: 184000 },
};

function api(rol = 'dueno', extra: Record<string, [number, unknown]> = {}) {
  return apiFalsa({
    '/v1/yo': [200, { correo: ANA.correo, es_superadmin: false, barberias: [{ ...CORTE, rol }] }],
    '/v1/barberias/1': [200, { ...CORTE, rol, estado: 'al_dia', moneda: 'COP' }],
    '/v1/barberias/1/servicios': [200, [{ id: 's1', activo: true }]],
    '/v1/barberias/1/barberos': [200, [{ ...SANTI, es_mio: rol === 'barbero' }]],
    '/v1/barberias/1/permisos': [200, []],
    '/v1/barberias/1/agenda': [200, DIA],
    '/v1/barberias/1/solicitudes': [200, [{}, {}]],
    '/v1/barberias/1/clientes': [200, { clientes: [], hay_mas: true, total: 128 }],
    ...extra,
  });
}
const abrir = () => montar('/b/el-corte/mas', authFalsa(ANA));

test('el dueño ve los ingresos, la próxima cita, las cifras y el menú', async () => {
  api();
  abrir();

  expect(await screen.findByText(/184\.000/)).toBeTruthy();
  expect(screen.getByText(/11:00 a\. m\..*Mateo/)).toBeTruthy();
  expect(screen.getByRole('img', { name: '3 de 9 citas atendidas' })).toBeTruthy();
  expect(await screen.findByText('128')).toBeTruthy();
  expect(screen.getByText('Abierto · cierra 7:00 p. m.')).toBeTruthy();
  const barberos = screen.getByRole('link', { name: /Barberos/ });
  expect(within(barberos).getByText('1 de 1 hoy')).toBeTruthy();
});

test('si el total de clientes no carga, muestra un guion y el resto sigue', async () => {
  api('dueno', { '/v1/barberias/1/clientes': [503, { codigo: 'no_disponible' }] });
  abrir();

  const tarjeta = (await screen.findByText('Clientes registrados')).parentElement!;
  expect(await within(tarjeta).findByText('—')).toBeTruthy();
  expect(screen.getByRole('link', { name: /Ajustes/ })).toBeTruthy();
});

test('el barbero no ve ingresos ni cifras', async () => {
  api('barbero', { '/v1/barberias/1/agenda': [200, { ...DIA, rol: 'barbero', resumen: { ...DIA.resumen, ingresos: null } }] });
  abrir();

  expect(await screen.findByRole('link', { name: /Mi horario/ })).toBeTruthy();
  expect(await screen.findByText(/11:00 a\. m\..*Mateo/)).toBeTruthy();
  expect(screen.queryByText('Ingresos de hoy')).toBeNull();
  expect(screen.queryByText('Clientes registrados')).toBeNull();
});
