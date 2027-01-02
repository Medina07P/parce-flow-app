import { expect, test } from 'vitest';
import type { CitaAgenda, EstadoCita } from '../../api/tipos';
import { mensaje, mensajeCalificacion, mensajeCambio } from './mensajes';

const cita = (estado: EstadoCita, celular: string | undefined = '573001234567') =>
  ({
    estado,
    celular,
    nombre: 'Julián',
    servicio: 'Corte',
    fecha: '2026-12-26',
    hora: '14:00',
  }) as CitaAgenda;

// Antes de la hora de la cita.
const antes = { hoy: '2026-12-26', ahora: '11:00' };

const texto = (estado: EstadoCita) =>
  decodeURIComponent(mensaje(cita(estado), 'El Corte', antes)!.enlace.split('text=')[1]);

test('cada estado tiene su mensaje, sin doble punto tras la hora', () => {
  expect(texto('reservada')).toBe(
    'Hola Julián, tu cita de Corte quedó confirmada para el sábado 26 de diciembre a las 2:00 p. m. El Corte',
  );
  expect(texto('confirmada')).toBe(
    'Hola Julián, te recordamos tu cita de Corte el sábado 26 de diciembre a las 2:00 p. m. El Corte',
  );
  expect(texto('cancelada')).toBe(
    'Hola Julián, tu cita de Corte del sábado 26 de diciembre a las 2:00 p. m. quedó cancelada. El Corte',
  );
});

test('el enlace va al celular y el botón dice para qué es', () => {
  const m = mensaje(cita('reservada'), 'El Corte', antes)!;
  expect(m.enlace).toContain('https://wa.me/573001234567?text=');
  expect(m.etiqueta).toBe('Escribir para confirmar por WhatsApp');
});

test('sin celular o con la asistencia marcada no hay mensaje', () => {
  expect(mensaje(cita('reservada', ''), 'El Corte', antes)).toBeNull();
  expect(mensaje(cita('completada'), 'El Corte', antes)).toBeNull();
  expect(mensaje(cita('no_asistio'), 'El Corte', antes)).toBeNull();
});

test('el aviso del cambio dice hoy, mañana o el día', () => {
  const aviso = (fecha: string) =>
    mensajeCambio({ ...cita('reservada'), fecha }, 'El Corte', '2026-12-26')!;
  expect(aviso('2026-12-26').texto).toBe(
    'Hola Julián, tu cita de Corte quedó para hoy a las 2:00 p. m. El Corte',
  );
  expect(aviso('2026-12-27').texto).toContain('quedó para mañana a las');
  expect(aviso('2026-12-28').texto).toContain('quedó para el lunes 28 de diciembre a las');
  expect(aviso('2026-12-26').enlace).toContain('https://wa.me/573001234567?text=Hola');
  expect(mensajeCambio(cita('reservada', ''), 'El Corte', '2026-12-26')).toBeNull();
});

test('confirmar, recordar y avisar un cambio llevan el enlace; cancelar, no', () => {
  const con = (estado: EstadoCita) => ({ ...cita(estado), codigo: 'abc' });
  const leer = (estado: EstadoCita) =>
    decodeURIComponent(mensaje(con(estado), 'El Corte', antes)!.enlace.split('text=')[1]);
  const linea = `\n\nConfirma o cancela aquí: ${window.location.origin}/c#abc`;
  expect(leer('reservada')).toContain(linea);
  expect(leer('confirmada')).toContain(linea);
  expect(leer('cancelada')).not.toContain('/c#');
  expect(mensajeCambio(con('confirmada'), 'El Corte', '2026-12-26')!.texto).toContain(linea);
});

test('el enlace no lleva el signo del indicativo', () => {
  const con = cita('reservada', '+573001234567');
  expect(mensaje(con, 'El Corte', antes)?.enlace).toContain('wa.me/573001234567?');
  expect(mensajeCambio(con, 'El Corte', '2026-12-26')?.enlace).toContain('wa.me/573001234567?');
});

test('pide la calificación con el enlace de la cita', () => {
  const atendida = { ...cita('completada'), codigo: 'abc' };
  const m = mensajeCalificacion(atendida, 'El Corte', 'Santi')!;
  expect(m.etiqueta).toBe('Pedir calificación');
  expect(decodeURIComponent(m.enlace.split('text=')[1])).toBe(
    `Hola Julián, gracias por venir a El Corte. ¿Cómo te fue con Santi? Califica aquí: ${window.location.origin}/c#abc`,
  );
  expect(mensajeCalificacion(cita('completada'), 'El Corte', 'Santi')).toBeNull();
  expect(mensajeCalificacion({ ...atendida, celular: undefined }, 'El Corte', 'Santi')).toBeNull();
});

test('desde la hora de la cita ya no se ofrece confirmar ni recordar', () => {
  const despues = { hoy: '2026-12-26', ahora: '14:00' };
  expect(mensaje(cita('reservada'), 'El Corte', despues)).toBeNull();
  expect(mensaje(cita('confirmada'), 'El Corte', despues)).toBeNull();
  expect(mensaje(cita('confirmada'), 'El Corte', { hoy: '2026-12-27', ahora: '08:00' })).toBeNull();
  expect(mensaje(cita('cancelada'), 'El Corte', despues)).not.toBeNull();
});
