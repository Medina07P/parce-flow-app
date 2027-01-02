import { fireEvent, screen, waitFor } from '@testing-library/react';
import { useEffect } from 'react';
import { expect, test, vi } from 'vitest';
import { apiFalsa, authFalsa, montar } from '../../pruebas/montar';

// El widget de Cloudflare no corre aquí: entrega el comprobante al aparecer.
vi.mock('./Turnstile', () => ({
  Turnstile: ({ alTener }: { alTener: (comprobante: string) => void }) => {
    useEffect(() => alTener('ok'), [alTener]);
    return null;
  },
}));

const BASE = '/v1/publico/barberias/el-corte';
const PORTADA = {
  nombre: 'El Corte',
  whatsapp: '3000000000',
  moneda: 'COP',
  hoy: '2026-12-26',
  recibe_reservas: true,
  servicios: [
    { id: 's1', nombre: 'Corte', duracion_min: 30, precio: 20000 },
    { id: 's2', nombre: 'Barba', duracion_min: 20, precio: 12000 },
  ],
  barberos: [
    {
      id: 'b1',
      nombre: 'Santiago',
      identificador: 'santiago',
      promedio: 4.8,
      calificaciones: 23,
      color: 0,
      descripcion: 'Degradados.',
      servicios: ['s1'],
    },
    {
      id: 'b2',
      nombre: 'Mateo',
      identificador: 'mateo',
      promedio: null,
      calificaciones: 0,
      color: 6,
      descripcion: '',
      servicios: ['s1', 's2'],
    },
  ],
};
const HORAS = `${BASE}/disponibilidad?servicios=s1&barbero=b1&fecha=2026-12-29`;
const CITA = {
  barbero: 'Santiago',
  servicio: 'Corte',
  fecha: '2026-12-29',
  hora: '15:00',
  inicio_utc: '2026-12-29T20:00:00Z',
  duracion_min: 30,
  precio: 20000,
  confirmada: true,
  codigo: 'abc',
};

function api(extra: Parameters<typeof apiFalsa>[0] = {}) {
  return apiFalsa({
    [BASE]: [200, PORTADA],
    [HORAS]: [200, { horas: ['09:00', '15:00'] }],
    [`POST ${BASE}/citas`]: [201, CITA],
    ...extra,
  });
}

const tocar = (nombre: RegExp) => fireEvent.click(screen.getByRole('radio', { name: nombre }));
const marcar = (nombre: RegExp) =>
  fireEvent.click(screen.getByRole('checkbox', { name: nombre }));
const escribir = (etiqueta: RegExp, value: string) =>
  fireEvent.change(screen.getByLabelText(etiqueta), { target: { value } });
const confirmar = () => fireEvent.click(screen.getByRole('button', { name: 'Confirmar reserva' }));

async function elegirHora() {
  const corte = await screen.findByRole('checkbox', { name: /^Corte/ });
  // Es una casilla: tocarla de nuevo la desmarcaría.
  if (!(corte as HTMLInputElement).checked) fireEvent.click(corte);
  tocar(/Santiago/);
  tocar(/Martes 29 de diciembre/);
  await screen.findByRole('radio', { name: '3:00 p. m.' });
  tocar(/3:00 p\. m\./);
}

async function llenar(autoriza = true) {
  await elegirHora();
  escribir(/^Nombre/, 'Camila');
  escribir(/Apellido/, 'Rojas');
  escribir(/Celular/, '300 000 0000');
  if (autoriza) fireEvent.click(screen.getByRole('checkbox', { name: /Autorizo a El Corte/ }));
}

const envios = (falsa: ReturnType<typeof api>) =>
  falsa.mock.calls.filter(([, o]) => o?.method === 'POST');

test('cada paso aparece al completar el anterior', async () => {
  api();
  const auth = authFalsa(null);
  montar('/b/el-corte', auth);

  await screen.findByRole('heading', { name: 'Servicio' });
  expect(screen.queryByRole('heading', { name: 'Barbero' })).toBeNull();
  marcar(/^Corte/);
  expect(screen.queryByRole('heading', { name: 'Día y hora' })).toBeNull();
  tocar(/Santiago/);
  expect(screen.queryByRole('heading', { name: 'Tus datos' })).toBeNull();
  tocar(/Martes 29 de diciembre/);
  await screen.findByRole('radio', { name: '3:00 p. m.' });
  tocar(/3:00 p\. m\./);
  screen.getByRole('heading', { name: 'Tus datos' });
  expect(auth.token).not.toHaveBeenCalled();
});

test('solo muestra a quienes hacen el servicio', async () => {
  api();
  montar('/b/el-corte', authFalsa(null));

  await screen.findByRole('checkbox', { name: /^Barba/ });
  marcar(/^Barba/);
  expect(screen.queryByRole('radio', { name: /Santiago/ })).toBeNull();
  screen.getByRole('radio', { name: /Mateo/ });
  screen.getByRole('radio', { name: /Cualquiera/ });
});

test('reserva y muestra la cita', async () => {
  const falsa = api();
  montar('/b/el-corte', authFalsa(null));
  await llenar();
  confirmar();

  await screen.findByRole('heading', { name: 'Tu cita quedó lista' });
  screen.getByText('Camila Rojas');
  screen.getByText('Martes 29 de diciembre');
  expect(screen.getByRole('link', { name: /WhatsApp/ }).getAttribute('href')).toContain(
    'https://wa.me/573000000000',
  );
  const [url, opciones] = envios(falsa)[0];
  expect(url).toBe(`${BASE}/citas`);
  expect(JSON.parse(opciones!.body as string)).toEqual({
    servicios: ['s1'],
    barbero: 'b1',
    fecha: '2026-12-29',
    hora: '15:00',
    nombre: 'Camila',
    apellido: 'Rojas',
    celular: '300 000 0000',
    nota: '',
    autoriza: true,
    cumple: null,
    volver: false,
    turnstile: 'ok',
  });
  const cabeceras = opciones!.headers as Record<string, string>;
  expect(cabeceras['Idempotency-Key']).toMatch(/^[0-9a-f-]{36}$/);
  expect(cabeceras.Authorization).toBeUndefined();
});

test('si la barbería confirma a mano, queda pendiente', async () => {
  api({ [`POST ${BASE}/citas`]: [201, { ...CITA, confirmada: false }] });
  montar('/b/el-corte', authFalsa(null));
  await llenar();
  confirmar();

  await screen.findByRole('heading', { name: 'Solicitud enviada' });
  screen.getByText('Pendiente');
});

test('sin autorización no envía nada', async () => {
  const falsa = api();
  montar('/b/el-corte', authFalsa(null));
  await llenar(false);
  confirmar();

  await screen.findByText('Marca la autorización para poder reservar.');
  expect(envios(falsa)).toHaveLength(0);
});

test('si toman la hora, avisa, recarga y conserva los datos', async () => {
  const falsa = api({ [`POST ${BASE}/citas`]: [409, { codigo: 'franja_ocupada' }] });
  montar('/b/el-corte', authFalsa(null));
  await llenar();
  confirmar();

  await screen.findByText(/Alguien acaba de tomar las 3:00 p\. m\./);
  await waitFor(() => expect(falsa.mock.calls.filter(([url]) => url === HORAS)).toHaveLength(2));
  await screen.findByRole('radio', { name: '9:00 a. m.' });
  tocar(/9:00 a\. m\./);
  expect((screen.getByLabelText(/^Nombre/) as HTMLInputElement).value).toBe('Camila');
});

test('un día sin horas lo dice', async () => {
  api({ [HORAS]: [200, { horas: [] }] });
  montar('/b/el-corte', authFalsa(null));
  await screen.findByRole('checkbox', { name: /^Corte/ });
  marcar(/^Corte/);
  tocar(/Santiago/);
  tocar(/Martes 29 de diciembre/);

  await screen.findByText('No quedan horas ese día. Elige otro.');
});

test('con tres citas manda a escribirle a la barbería', async () => {
  api({ [`POST ${BASE}/citas`]: [429, { codigo: 'limite_de_citas' }] });
  montar('/b/el-corte', authFalsa(null));
  await llenar();
  confirmar();

  await screen.findByRole('heading', { name: 'Ya tienes 3 citas' });
  screen.getByRole('link', { name: /WhatsApp/ });
});

test('una barbería que no recibe reservas lo dice', async () => {
  api({
    [BASE]: [200, { ...PORTADA, recibe_reservas: false, servicios: [], barberos: [] }],
  });
  montar('/b/el-corte', authFalsa(null));

  await screen.findByRole('heading', { name: 'No está recibiendo reservas' });
});

test('un enlace que no existe lo dice', async () => {
  api();
  montar('/b/no-existe', authFalsa(null));

  await screen.findByRole('heading', { name: 'No encontramos esa barbería' });
});

test('al terminar se ofrece el enlace de la cita', async () => {
  api();
  montar('/b/el-corte', authFalsa(null));
  await llenar();
  confirmar();
  const ver = await screen.findByRole('link', { name: 'Ver mi cita' });
  expect(ver.getAttribute('href')).toBe('/c#abc');
  screen.getByRole('button', { name: 'Copiar enlace' });
});

test('con «Reservar con» el barbero llega elegido y solo salen sus servicios', async () => {
  api();
  montar('/b/el-corte?barbero=santiago', authFalsa(null));

  await screen.findByText(/Reservas con/);
  expect(screen.queryByRole('radio', { name: /^Barba/ })).toBeNull();
  expect(screen.queryByRole('heading', { name: 'Día y hora' })).toBeNull();
  marcar(/^Corte/);
  expect(screen.getByRole('radio', { name: /Santiago/ })).toHaveProperty('checked', true);
  expect(screen.getByRole('heading', { name: 'Día y hora' })).toBeTruthy();
});

const MARCA = {
  logo: 'l.jpg',
  portada: 'p.jpg',
  descripcion: 'Sin afán.',
  direccion: 'Calle 5 # 12-40',
  mapa: 'https://waze.com/ul',
  instagram: 'https://instagram.com/elcorte',
  tiktok: null,
  youtube: null,
  facebook: null,
  paleta: 'mora',
};

test('muestra la página de la barbería con su paleta', async () => {
  api({ [BASE]: [200, { ...PORTADA, ...MARCA }] });
  const { unmount } = montar('/b/el-corte', authFalsa(null));

  await screen.findByRole('heading', { level: 1, name: 'El Corte' });
  expect(screen.getAllByText('El Corte')).toHaveLength(1);
  expect(document.querySelector('img[src="/v1/fotos/p.jpg"]')).not.toBeNull();
  expect(document.querySelector('img[src="/v1/fotos/l.jpg"]')).not.toBeNull();
  screen.getByText('Sin afán.');
  screen.getByText('Calle 5 # 12-40');
  const llegar = screen.getByRole('link', { name: 'Cómo llegar' });
  expect(llegar.getAttribute('href')).toBe('https://waze.com/ul');
  expect(llegar.getAttribute('target')).toBe('_blank');
  expect(llegar.getAttribute('rel')).toBe('noopener noreferrer');
  expect(screen.getByRole('link', { name: 'Instagram' })).toBeDefined();
  expect(screen.queryByRole('link', { name: 'TikTok' })).toBeNull();
  await waitFor(() => expect(document.documentElement.dataset.paleta).toBe('mora'));

  unmount();
  expect(document.documentElement.dataset.paleta).toBeUndefined();
});

test('con color propio pinta la página, sin claro ni oscuro, y al salir lo quita', async () => {
  document.documentElement.dataset.tema = 'claro';
  api({ [BASE]: [200, { ...PORTADA, ...MARCA, fondo: '#102030' }] });
  const { unmount } = montar('/b/el-corte', authFalsa(null));
  const raiz = document.documentElement;

  await screen.findByRole('heading', { level: 1, name: 'El Corte' });
  await waitFor(() => expect(raiz.style.getPropertyValue('--fondo')).toBe('#102030'));
  expect(raiz.dataset.tema).toBe('oscuro');
  expect(screen.queryByRole('group', { name: 'Tema' })).toBeNull();

  unmount();
  expect(raiz.style.getPropertyValue('--fondo')).toBe('');
  expect(raiz.dataset.tema).toBe('claro');
});

test('sin datos de la barbería no aparece nada de eso', async () => {
  api();
  montar('/b/el-corte', authFalsa(null));

  await screen.findByRole('checkbox', { name: /^Corte/ });
  expect(document.querySelector('img')).toBeNull();
  expect(screen.queryByRole('link', { name: 'Cómo llegar' })).toBeNull();
  expect(screen.queryByRole('navigation', { name: 'Redes de El Corte' })).toBeNull();
});

test('privacidad no lleva la paleta de ninguna barbería', async () => {
  montar('/privacidad', authFalsa(null));
  await screen.findByRole('heading', { level: 1 });
  expect(document.documentElement.dataset.paleta).toBeUndefined();
});

test('al quedar lista la cita, el encabezado vuelve a decir de quién es', async () => {
  api({ [BASE]: [200, { ...PORTADA, ...MARCA }] });
  montar('/b/el-corte', authFalsa(null));

  await elegirHora();
  await llenar();
  confirmar();
  await screen.findByRole('heading', { name: 'Tu cita quedó lista' });
  expect(screen.getByRole('banner').textContent).toContain('El Corte');
});

test('cada barbero muestra su promedio al elegirlo', async () => {
  api();
  montar('/b/el-corte', authFalsa(null));
  fireEvent.click(await screen.findByRole('checkbox', { name: /Corte/ }));
  await screen.findByText('4,8 (23)');
});

test('con cuenta, los datos llegan llenos y no pisan lo escrito', async () => {
  let responder = () => {};
  const espera = new Promise<void>((listo) => (responder = listo));
  const falsa = api();
  const base = falsa.getMockImplementation()!;
  falsa.mockImplementation(async (url, opciones) => {
    if (url !== '/v1/mi/cuenta') return base(url, opciones);
    await espera;
    return new Response(JSON.stringify({ nombre: 'Leo Díaz Ruiz', celular: '+573001234567' }));
  });
  montar('/b/el-corte', authFalsa({ correo: 'leo@b.co', verificado: false }));
  await elegirHora();
  escribir(/^Nombre/, 'Camila');
  responder();
  await waitFor(() =>
    expect(screen.getByLabelText<HTMLInputElement>(/Celular/).value).toBe('+573001234567'),
  );
  expect(screen.getByLabelText<HTMLInputElement>(/^Nombre/).value).toBe('Camila');
  expect(screen.getByLabelText<HTMLInputElement>(/Apellido/).value).toBe('Díaz Ruiz');
});

test('suma varios servicios y solo ofrece a quien hace todos', async () => {
  const falsa = api({
    [`${BASE}/disponibilidad?servicios=s1%2Cs2&barbero=b2&fecha=2026-12-29`]: [
      200,
      { horas: ['15:00'] },
    ],
  });
  montar('/b/el-corte', authFalsa(null));

  await screen.findByRole('checkbox', { name: /^Corte/ });
  marcar(/^Corte/);
  marcar(/^Barba/);
  expect(screen.queryByRole('radio', { name: /Santiago/ })).toBeNull();
  screen.getByText('Corte + Barba');
  screen.getByText(/32\.000/);
  tocar(/Mateo/);
  tocar(/Martes 29 de diciembre/);
  await screen.findByRole('radio', { name: '3:00 p. m.' });
  tocar(/3:00 p\. m\./);
  escribir(/^Nombre/, 'Camila');
  escribir(/Apellido/, 'Rojas');
  escribir(/Celular/, '300 000 0000');
  fireEvent.click(screen.getByRole('checkbox', { name: /Autorizo a El Corte/ }));
  confirmar();

  await screen.findByRole('heading', { name: 'Tu cita quedó lista' });
  expect(JSON.parse(envios(falsa)[0][1]!.body as string).servicios).toEqual(['s1', 's2']);
});

test('si nadie hace la combinación, lo dice', async () => {
  api({
    [BASE]: [
      200,
      { ...PORTADA, barberos: [PORTADA.barberos[0], { ...PORTADA.barberos[1], servicios: ['s2'] }] },
    ],
  });
  montar('/b/el-corte', authFalsa(null));

  await screen.findByRole('checkbox', { name: /^Corte/ });
  marcar(/^Corte/);
  marcar(/^Barba/);
  screen.getByText('Ningún barbero hace esos servicios juntos. Resérvalos por separado.');
});

test('«Reservar de nuevo» llega con los servicios marcados', async () => {
  api();
  montar('/b/el-corte?servicios=s1,s2,ya-no-existe', authFalsa(null));

  const corte = await screen.findByRole('checkbox', { name: /^Corte/ });
  expect((corte as HTMLInputElement).checked).toBe(true);
  expect((screen.getByRole('checkbox', { name: /^Barba/ }) as HTMLInputElement).checked).toBe(true);
});

test('«Cualquiera» se suelta si nadie hace la combinación', async () => {
  api({
    [BASE]: [
      200,
      { ...PORTADA, barberos: [PORTADA.barberos[0], { ...PORTADA.barberos[1], servicios: ['s2'] }] },
    ],
  });
  montar('/b/el-corte', authFalsa(null));

  await screen.findByRole('checkbox', { name: /^Corte/ });
  marcar(/^Corte/);
  tocar(/Cualquiera/);
  screen.getByRole('heading', { name: 'Día y hora' });
  marcar(/^Barba/);
  expect(screen.queryByRole('heading', { name: 'Día y hora' })).toBeNull();
});

test('la casilla para volver solo sale si la barbería la ofrece', async () => {
  api();
  montar('/b/el-corte', authFalsa(null));
  await llenar();
  expect(screen.queryByRole('checkbox', { name: /Avísame cuando me toque volver/ })).toBeNull();
});

test('marcada, viaja con la reserva', async () => {
  const falsa = api({ [BASE]: [200, { ...PORTADA, volver: true }] });
  montar('/b/el-corte', authFalsa(null));
  await llenar();
  marcar(/Avísame cuando me toque volver/);
  confirmar();
  await waitFor(() => expect(envios(falsa).length).toBe(1));
  expect(JSON.parse(String(envios(falsa)[0][1]?.body)).volver).toBe(true);
});

async function diaLleno(extra: Parameters<typeof apiFalsa>[0] = {}) {
  const fetchFalso = api({ [HORAS]: [200, { horas: [], espera: true }], ...extra });
  montar('/b/el-corte', authFalsa(null));
  fireEvent.click(await screen.findByRole('checkbox', { name: /^Corte/ }));
  tocar(/Santiago/);
  tocar(/Martes 29 de diciembre/);
  fireEvent.click(await screen.findByRole('button', { name: 'Avísenme si se libera' }));
  return fetchFalso;
}

test('un día lleno deja anotarse en espera', async () => {
  const fetchFalso = await diaLleno({ [`POST ${BASE}/espera`]: [201, { anotado: true }] });
  escribir(/Nombre/, 'Camila');
  escribir(/Celular/, '3001234567');
  marcar(/Autorizo/);
  fireEvent.click(screen.getByRole('button', { name: 'Anotarme' }));

  await screen.findByText(/El Corte te escribirá si se libera/);
  const [, envio] = fetchFalso.mock.calls.find(([, o]) => o?.method === 'POST')!;
  expect(JSON.parse(envio!.body as string)).toEqual({
    servicios: ['s1'],
    barbero: 'b1',
    fecha: '2026-12-29',
    nombre: 'Camila',
    celular: '3001234567',
    autoriza: true,
    turnstile: 'ok',
  });
});

test('sin autorizar no se envía', async () => {
  const fetchFalso = await diaLleno();
  fireEvent.click(screen.getByRole('button', { name: 'Anotarme' }));
  await screen.findByRole('alert');
  expect(fetchFalso.mock.calls.every(([, o]) => o?.method !== 'POST')).toBe(true);
});
