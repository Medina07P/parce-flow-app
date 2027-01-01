import { expect, test, vi } from 'vitest';
import { ErrorApi, type Opciones } from '../api/cliente';
import type { CitaAgenda, DiaAgenda } from '../api/tipos';
import { conPendientes, descartar, encolar, idLocal, leerCola, sincronizar } from './cola';
import type { Pendiente } from './cola';

const cita = (id: string, estado = 'confirmada', hora = '10:00') =>
  ({ id, fecha: '2026-12-31', hora, precio: 20000, estado }) as CitaAgenda;

const alta = (clave: string): Pendiente => ({
  tipo: 'crear',
  clave,
  barberia: '1',
  cita: cita(idLocal(clave)),
  cuerpo: { barbero_id: 'b1' } as never,
});

const marca = (clave: string, c: CitaAgenda, hacia = 'completada'): Pendiente => ({
  tipo: 'estado',
  clave,
  barberia: '1',
  cita: c,
  hacia: hacia as never,
});

test('sube en orden y lo marcado sobre una cita nueva usa el id que dio el servidor', async () => {
  encolar(alta('k1'));
  encolar(marca('k2', cita(idLocal('k1'))));
  const enviar = vi.fn<(ruta: string, opciones: Opciones) => Promise<CitaAgenda>>(async () =>
    cita('real'),
  );
  expect(await sincronizar(enviar)).toBe(2);
  expect(enviar.mock.calls).toEqual([
    [
      '/barberias/1/citas',
      expect.objectContaining({
        cuerpo: { barbero_id: 'b1', sin_conexion: true },
        cabeceras: { 'Idempotency-Key': 'k1' },
      }),
    ],
    [
      '/barberias/1/citas/real/estado',
      expect.objectContaining({
        cuerpo: { estado: 'completada', estado_visto: 'confirmada' },
        cabeceras: { 'Idempotency-Key': 'k2' },
      }),
    ],
  ]);
  expect(leerCola()).toEqual([]);
});

test('sin red se detiene y conserva todo', async () => {
  encolar(marca('k1', cita('c1')));
  for (const fallo of [new TypeError('sin red'), new ErrorApi('no_disponible')]) {
    expect(await sincronizar(async () => Promise.reject(fallo))).toBe(0);
  }
  expect(leerCola()[0].rechazo).toBeUndefined();
});

test('lo rechazado queda a la vista, frena lo suyo y deja seguir lo demás', async () => {
  encolar(alta('k1'));
  encolar(marca('k2', cita(idLocal('k1'))));
  encolar(marca('k3', cita('c9')));
  const enviar = vi.fn(async (ruta: string) => {
    if (ruta.endsWith('/citas')) throw new ErrorApi('franja_ocupada');
    return cita('c9', 'completada');
  });
  expect(await sincronizar(enviar)).toBe(1);
  expect(enviar).toHaveBeenCalledTimes(2);
  expect(leerCola().map((p) => [p.clave, p.rechazo?.codigo])).toEqual([
    ['k1', 'franja_ocupada'],
    ['k2', undefined],
  ]);
  descartar('k1');
  expect(leerCola()).toEqual([]);
});

test('la agenda muestra lo pendiente como «por subir» y rehace el resumen', () => {
  const dia = {
    fecha: '2026-12-31',
    citas: [cita('c1', 'confirmada', '11:00')],
    resumen: { citas: 1, por_confirmar: 0, atendidas: 0, ingresos: 0 },
  } as unknown as DiaAgenda;
  const vista = conPendientes(dia, '1', [alta('k1'), marca('k2', cita('c1'))]);
  expect(vista.citas.map((c) => [c.id, c.estado, 'por_subir' in c])).toEqual([
    ['local:k1', 'confirmada', true],
    ['c1', 'completada', true],
  ]);
  expect(vista.resumen).toEqual({ citas: 2, por_confirmar: 0, atendidas: 1, ingresos: 20000 });
  expect(conPendientes(dia, '2', [alta('k1')])).toBe(dia);
});

test('un cambio de estado rechazado no frena lo que se haga después', async () => {
  encolar({ ...marca('k1', cita('c1')), rechazo: { codigo: 'cita_cambio' } });
  encolar(marca('k2', cita('c1'), 'no_asistio'));
  expect(await sincronizar(async () => cita('c1', 'no_asistio'))).toBe(1);
  expect(leerCola().map((p) => p.clave)).toEqual(['k1']);
});

test('el medio de pago se ve pendiente y sube después del estado', async () => {
  const dia = {
    fecha: '2026-12-31',
    caja: true,
    citas: [cita('c1')],
    resumen: { citas: 1, por_confirmar: 0, atendidas: 0, ingresos: 0 },
  } as unknown as DiaAgenda;
  const pago: Pendiente = {
    tipo: 'pago',
    clave: 'k2',
    barberia: '1',
    cita: cita('c1', 'completada'),
    medio: 'nequi',
  };
  const atendida = marca('k1', cita('c1'));
  expect(conPendientes(dia, '1', [atendida]).citas[0].en_caja).toBe(true);
  expect(conPendientes(dia, '1', [atendida, pago]).citas[0].medio_pago).toBe('nequi');
  const deshecha = marca('k3', cita('c1', 'completada'), 'confirmada');
  const vuelta = conPendientes(dia, '1', [atendida, pago, deshecha]).citas[0];
  expect([vuelta.en_caja, vuelta.medio_pago]).toEqual([false, undefined]);

  encolar(atendida);
  encolar(pago);
  const enviar = vi.fn<(ruta: string, opciones: Opciones) => Promise<CitaAgenda>>(async () =>
    cita('c1', 'completada'),
  );
  expect(await sincronizar(enviar)).toBe(2);
  expect(enviar.mock.calls[1]).toEqual([
    '/barberias/1/citas/c1/pago',
    expect.objectContaining({ metodo: 'PUT', cuerpo: { medio: 'nequi' } }),
  ]);
});

test('lo marcado sin conexión dice cuántos minutos hace del toque', async () => {
  vi.useFakeTimers({ toFake: ['Date'] });
  vi.setSystemTime(new Date(2026, 11, 31, 10, 47));
  const tocado = new Date(2026, 11, 31, 10, 17).getTime();
  encolar({ ...marca('k1', cita('c1')), tocado } as Pendiente);
  const enviar = vi.fn<(ruta: string, opciones: Opciones) => Promise<CitaAgenda>>(async () =>
    cita('c1', 'completada'),
  );
  await sincronizar(enviar);
  expect(enviar.mock.calls[0][1].cuerpo).toEqual({
    estado: 'completada',
    estado_visto: 'confirmada',
    hace_min: 30,
  });
  vi.useRealTimers();
});

test('mientras sube, la agenda ya muestra el fin real', () => {
  const tocado = new Date(2026, 11, 31, 10, 17).getTime();
  const base = { ...cita('c1'), duracion_min: 30, ocupa_min: 30 };
  const dia = { fecha: '2026-12-31', citas: [base], resumen: {}, caja: false } as never;
  const vista = conPendientes(dia, '1', [{ ...marca('k1', base), tocado } as Pendiente]);
  expect(vista.citas[0].ocupa_min).toBe(15);
});
