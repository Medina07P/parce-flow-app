import { fireEvent, screen, within } from '@testing-library/react';
import { expect, test, vi } from 'vitest';
import { ANA, apiFalsa, authFalsa, montar } from '../../pruebas/montar';

const DETALLE = {
  id: '1',
  slug: 'el-corte',
  nombre: 'El Corte',
  zona_horaria: 'America/Bogota',
  moneda: 'COP',
  paga_hasta: '2027-01-18',
  siguiente_paga_hasta: '2027-02-18',
  estado: 'al_dia',
  duenos: [{ id: 'd1', correo: 'ana@b.co', activo: true }],
  pagos: [],
};
const DOS = {
  ...DETALLE,
  duenos: [...DETALLE.duenos, { id: 'd2', correo: 'luis@b.co', activo: false }],
};

const escribir = (etiqueta: string | RegExp, valor: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), { target: { value: valor } });
const pulsar = (nombre: string | RegExp) =>
  fireEvent.click(screen.getByRole('button', { name: nombre }));

type Falsa = ReturnType<typeof apiFalsa>;
const envios = (api: Falsa, metodo: string) =>
  api.mock.calls
    .filter(([, opciones]) => opciones?.method === metodo)
    .map(([url, opciones]) => ({
      url,
      cabeceras: opciones?.headers as Record<string, string>,
      cuerpo: opciones?.body ? (JSON.parse(opciones.body as string) as unknown) : null,
    }));

test('la lista enlaza a cada barbería y muestra su estado', async () => {
  apiFalsa({
    '/v1/admin/barberias': [
      200,
      [{ id: '1', slug: 'la-45', nombre: 'La 45', paga_hasta: '2026-12-12', estado: 'vencida' }],
    ],
  });
  montar('/admin', authFalsa(ANA));

  const enlace = await screen.findByRole('link', { name: /La 45/ });
  expect(enlace.getAttribute('href')).toBe('/admin/barberias/1');
  expect(within(enlace).getByText('Vencida')).toBeTruthy();
});

test('sin barberías invita a crear la primera', async () => {
  apiFalsa({ '/v1/admin/barberias': [200, []] });
  montar('/admin', authFalsa(ANA));

  await screen.findByText(/Aún no hay barberías/);
  expect(screen.getByRole('link', { name: 'Nueva barbería' })).toBeTruthy();
});

test('quien no es superadministrador ve sin permiso', async () => {
  apiFalsa({ '/v1/admin/barberias': [403, { codigo: 'sin_permiso' }] });
  montar('/admin', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'Sin permiso' });
  expect(screen.queryByRole('button', { name: 'Reintentar' })).toBeNull();
});

test('propone el enlace y conserva lo escrito si está ocupado', async () => {
  const api = apiFalsa({ 'POST /v1/admin/barberias': [409, { codigo: 'enlace_ocupado' }] });
  montar('/admin/barberias/nueva', authFalsa(ANA));

  escribir('Nombre', 'Peluquería Ñandú');
  const enlace = screen.getByLabelText<HTMLInputElement>(/Enlace de reservas/);
  expect(enlace.value).toBe('peluqueria-nandu');
  escribir('Correo del dueño', 'ana@b.co');
  pulsar('Crear barbería');

  await screen.findByText(/Ese enlace ya está ocupado/);
  expect(screen.getByLabelText<HTMLInputElement>('Nombre').value).toBe('Peluquería Ñandú');
  expect(envios(api, 'POST')[0].cuerpo).toMatchObject({
    slug: 'peluqueria-nandu',
    correo_dueno: 'ana@b.co',
    moneda: 'COP',
    zona_horaria: 'America/Bogota',
  });
});

test('el pago propone la fecha y no cambia de clave al reintentar', async () => {
  const api = apiFalsa({
    '/v1/admin/barberias/1': [200, DETALLE],
    'POST /v1/admin/barberias/1/pagos': [503, { codigo: 'no_disponible' }],
  });
  montar('/admin/barberias/1', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'El Corte' });
  pulsar('Registrar pago');
  expect(screen.getByLabelText<HTMLInputElement>(/Queda paga hasta/).value).toBe('2027-02-18');
  pulsar('Guardar pago');
  await screen.findByRole('alert');
  pulsar('Guardar pago');
  await screen.findByRole('alert');

  const [primero, segundo] = envios(api, 'POST');
  expect(primero.cuerpo).toMatchObject({ valor: 40000, medio: 'nequi' });
  expect(primero.cabeceras['Idempotency-Key']).toBeTruthy();
  expect(segundo.cabeceras['Idempotency-Key']).toBe(primero.cabeceras['Idempotency-Key']);
});

test('suspender pide confirmación antes de enviar', async () => {
  const api = apiFalsa({
    '/v1/admin/barberias/1': [200, DETALLE],
    'PATCH /v1/admin/barberias/1': [200, { ...DETALLE, estado: 'suspendida' }],
  });
  montar('/admin/barberias/1', authFalsa(ANA));

  await screen.findByRole('heading', { name: 'El Corte' });
  pulsar('Suspender barbería');
  expect(envios(api, 'PATCH')).toHaveLength(0);
  pulsar('No, volver');
  pulsar('Suspender barbería');
  pulsar('Sí, suspender');

  await screen.findByRole('button', { name: 'Reactivar barbería' });
  expect(envios(api, 'PATCH')).toHaveLength(1);
  expect(envios(api, 'PATCH')[0].cuerpo).toEqual({ suspendida: true });
});

test('el único dueño no se puede quitar', async () => {
  apiFalsa({ '/v1/admin/barberias/1': [200, DETALLE] });
  montar('/admin/barberias/1', authFalsa(ANA));

  const quitar = await screen.findByRole<HTMLButtonElement>('button', { name: 'Quitar ana@b.co' });
  expect(quitar.disabled).toBe(true);
});

test('quitar un dueño pide confirmación', async () => {
  const api = apiFalsa({
    '/v1/admin/barberias/1': [200, DOS],
    'DELETE /v1/admin/barberias/1/duenos/d2': [200, DETALLE],
  });
  montar('/admin/barberias/1', authFalsa(ANA));

  await screen.findByText('Invitación pendiente');
  pulsar('Quitar luis@b.co');
  expect(envios(api, 'DELETE')).toHaveLength(0);
  pulsar('Sí, quitar');

  await screen.findByText(/Es el único dueño/);
  expect(envios(api, 'DELETE')).toHaveLength(1);
});

test('filtra las que están en prueba y las que pidieron premium', async () => {
  const fila = { paga_hasta: '2027-01-07', estado: 'al_dia', pidio_premium: false, paso: null };
  apiFalsa({
    '/v1/admin/barberias': [
      200,
      [
        { ...fila, id: '1', slug: 'a', nombre: 'Antigua', en_prueba: false },
        { ...fila, id: '2', slug: 'b', nombre: 'Reciente', en_prueba: true, paso: 'lista' },
        {
          ...fila,
          id: '3',
          slug: 'c',
          nombre: 'Decidida',
          en_prueba: true,
          pidio_premium: true,
          paso: 'pidio_premium',
        },
      ],
    ],
  });
  montar('/admin', authFalsa(ANA));

  await screen.findByRole('link', { name: /Antigua/ });
  pulsar('En prueba');
  expect(screen.queryByRole('link', { name: /Antigua/ })).toBeNull();
  expect(screen.getByText('Lista para reservar')).toBeTruthy();
  pulsar('Pidió premium');
  expect(screen.queryByRole('link', { name: /Reciente/ })).toBeNull();
  expect(screen.getByRole('link', { name: /Decidida/ })).toBeTruthy();
});

test('la ficha dice en qué paso va y deja escribirle al dueño', async () => {
  apiFalsa({
    '/v1/admin/barberias/1': [
      200,
      { ...DETALLE, paso: 'primera_reserva', celular: '3001112233', pidio_premium: false },
    ],
  });
  montar('/admin/barberias/1', authFalsa(ANA));

  await screen.findByText('Ya tiene reservas');
  const enlace = screen.getByRole('link', { name: 'Escribir al 3001112233' });
  expect(enlace.getAttribute('href')).toBe('https://wa.me/573001112233');
});

const FALLO = {
  id: 'e1',
  mensaje: 'TypeError: x is undefined',
  traza: 'at Agenda (index.js:1:2)',
  pantalla: '/b/:slug/panel',
  version: 'v2.2.0',
  equipo: 'Android, Chrome',
  veces: 3,
  primera: '2027-01-01 09:00',
  ultima: '2027-01-01 15:30',
};

test('lista los errores y «Resuelto» lo manda quitar', async () => {
  const api = apiFalsa({
    '/v1/admin/errores': [200, [FALLO]],
    'DELETE /v1/admin/errores/e1': [204, null],
  });
  montar('/admin/errores', authFalsa(ANA));

  await screen.findByText('TypeError: x is undefined');
  expect(screen.getByText('/b/:slug/panel · v2.2.0 · Android, Chrome')).toBeTruthy();
  expect(screen.getByText(/3 veces/).textContent).toMatch(/9:00.*3:30/);
  expect(screen.getByText('at Agenda (index.js:1:2)')).toBeTruthy();
  pulsar('Resuelto');

  await vi.waitFor(() => expect(envios(api, 'DELETE')[0].url).toBe('/v1/admin/errores/e1'));
});

test('sin errores lo dice', async () => {
  apiFalsa({ '/v1/admin/errores': [200, []] });
  montar('/admin/errores', authFalsa(ANA));

  await screen.findByText('No hay errores.');
});
