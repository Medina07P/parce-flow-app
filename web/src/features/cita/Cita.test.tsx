import { fireEvent, screen, waitFor } from '@testing-library/react';
import { expect, test } from 'vitest';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const RUTA = '/v1/publico/cita';
const CITA = {
  slug: 'el-corte',
  barberia: 'El Corte',
  whatsapp: '3000000000',
  moneda: 'COP',
  nombre: 'Camila',
  servicio: 'Corte',
  barbero: 'Santiago',
  precio: 20000,
  duracion_min: 30,
  fecha: '2026-12-29',
  hora: '15:00',
  inicio_utc: '2026-12-29T20:00:00Z',
  hoy: '2026-12-29',
  estado: 'confirmada',
  cancelada_por: null,
  asiste: false,
  movida: false,
  pasada: false,
  en_plazo: true,
  cancelar_hasta_fecha: '2026-12-29',
  cancelar_hasta_hora: '13:00',
};

const abrir = (cambio: object = {}, extra: Parameters<typeof apiFalsa>[0] = {}) => {
  const falsa = apiFalsa({ [RUTA]: [200, { ...CITA, ...cambio }], ...extra });
  montar('/c#abc', authFalsa(null));
  return falsa;
};

const boton = (name: string) => screen.queryByRole('button', { name });

test('el código viaja en la cabecera y abrir no cambia nada', async () => {
  const falsa = abrir();
  await screen.findByRole('heading', { name: 'Tu cita' });
  expect(falsa.mock.calls).toHaveLength(1);
  const [url, opciones] = falsa.mock.calls[0];
  expect(url).toBe(RUTA);
  expect(opciones?.headers).toMatchObject({ 'X-Codigo-Cita': 'abc' });
  screen.getByText('Puedes cancelar hasta hoy a la 1:00 p. m.');
});

test('confirma la asistencia', async () => {
  const falsa = abrir({}, { [`POST ${RUTA}/asistencia`]: [200, { ...CITA, asiste: true }] });
  fireEvent.click(await screen.findByRole('button', { name: 'Confirmar que asisto' }));
  await screen.findByText('Confirmaste que asistes');
  screen.getByText('Asistencia confirmada');
  expect(boton('Confirmar que asisto')).toBeNull();
  expect(JSON.parse(String(falsa.mock.calls[1][1]?.body))).toEqual({ visto: CITA.inicio_utc });
});

test('cancelar pide confirmación', async () => {
  const cancelada = { ...CITA, estado: 'cancelada', cancelada_por: 'cliente' };
  const falsa = abrir({}, { [`POST ${RUTA}/cancelacion`]: [200, cancelada] });
  fireEvent.click(await screen.findByRole('button', { name: 'Cancelar mi cita' }));
  expect(falsa.mock.calls).toHaveLength(1);
  fireEvent.click(screen.getByRole('button', { name: 'Sí, cancelar mi cita' }));
  await screen.findByRole('heading', { name: 'Cancelaste tu cita' });
  screen.getByText('Cita cancelada');
  const otra = screen.getByRole('link', { name: 'Reservar otra cita' });
  expect(otra.getAttribute('href')).toBe('/b/el-corte');
});

test('pasado el plazo se cancela por WhatsApp', async () => {
  abrir({ en_plazo: false });
  await screen.findByRole('link', { name: 'Escribir por WhatsApp' });
  expect(boton('Cancelar mi cita')).toBeNull();
  expect(boton('Confirmar que asisto')).not.toBeNull();
});

test('una cita pasada solo se consulta', async () => {
  abrir({ pasada: true });
  await screen.findByRole('heading', { name: 'Tu cita ya pasó' });
  expect(boton('Confirmar que asisto')).toBeNull();
  expect(boton('Cancelar mi cita')).toBeNull();
});

test('dice quién canceló', async () => {
  abrir({ estado: 'cancelada', cancelada_por: 'dueno' });
  await screen.findByRole('heading', { name: 'La barbería canceló tu cita' });
});

test('avisa que la barbería la movió', async () => {
  abrir({ movida: true });
  await screen.findByText('La barbería la movió. Esta es la hora nueva.');
});

test('si la cita cambió, vuelve a leerla y lo dice', async () => {
  const falsa = abrir({}, { [`POST ${RUTA}/asistencia`]: [409, { codigo: 'cita_cambio' }] });
  fireEvent.click(await screen.findByRole('button', { name: 'Confirmar que asisto' }));
  await screen.findByText('La cita cambió. Revisa los datos y vuelve a intentarlo.');
  await screen.findByRole('heading', { name: 'Tu cita' });
  expect(falsa.mock.calls).toHaveLength(3);
});

test('un código malo o ausente no abre nada', async () => {
  apiFalsa({ [RUTA]: [404, { codigo: 'cita_no_encontrada' }] });
  montar('/c#malo', authFalsa(null));
  await screen.findByRole('heading', { name: 'No encontramos esa cita' });
});

test('un enlace cortado con puntos suspensivos no se confunde con falta de conexión', async () => {
  const falsa = apiFalsa({});
  montar('/c#abc…', authFalsa(null));
  await screen.findByRole('heading', { name: 'No encontramos esa cita' });
  expect(falsa).not.toHaveBeenCalled();
});

test('lleva la paleta, el logo, dónde es y cómo llegar', async () => {
  abrir({ logo: 'l.jpg', paleta: 'caribe', direccion: 'Calle 5', mapa: 'https://waze.com/ul' });
  await screen.findByRole('heading', { name: 'Tu cita' });
  await waitFor(() => expect(document.documentElement.dataset.paleta).toBe('caribe'));
  expect(screen.getAllByRole('contentinfo')).toHaveLength(1);
  expect(document.querySelector('img[src="/v1/fotos/l.jpg"]')).not.toBeNull();
  screen.getByText('Dónde');
  screen.getByText('Calle 5');
  const llegar = screen.getByRole('link', { name: 'Cómo llegar' });
  expect(llegar.getAttribute('rel')).toBe('noopener noreferrer');
});

test('sin dirección ni mapa no los menciona', async () => {
  abrir();
  await screen.findByRole('heading', { name: 'Tu cita' });
  expect(screen.queryByText('Dónde')).toBeNull();
  expect(screen.queryByRole('link', { name: 'Cómo llegar' })).toBeNull();
});
