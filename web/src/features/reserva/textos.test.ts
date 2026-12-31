import { expect, test } from 'vitest';
import { enlaceWhatsapp } from '../../api/whatsapp';
import { calendario, diasDesde, pesos, porJornada } from './textos';

test('ofrece hoy y los 45 días siguientes', () => {
  const dias = diasDesde('2026-12-26');
  expect(dias).toHaveLength(46);
  expect(dias[0]).toEqual({
    fecha: '2026-12-26',
    corto: 'Hoy',
    numero: 26,
    largo: 'Sábado 26 de diciembre',
    mes: 'diciembre',
  });
  expect(dias[1].corto).toBe('Dom');
  expect(dias[45].fecha).toBe('2027-02-09');
});

test('separa la mañana de la tarde y omite la que no tiene horas', () => {
  expect(porJornada(['11:40', '12:00', '14:00'])).toEqual([
    { titulo: 'Mañana', horas: ['11:40'] },
    { titulo: 'Tarde', horas: ['12:00', '14:00'] },
  ]);
  expect(porJornada(['09:00'])).toEqual([{ titulo: 'Mañana', horas: ['09:00'] }]);
});

test('escribe el valor en pesos sin decimales', () => {
  expect(pesos(20000, 'COP').replace(/\s/g, ' ')).toBe('$ 20.000');
});

test('completa el indicativo de un celular colombiano', () => {
  expect(enlaceWhatsapp('3001234567', 'Hola, ¿qué tal?')).toBe(
    'https://wa.me/573001234567?text=Hola%2C%20%C2%BFqu%C3%A9%20tal%3F',
  );
  expect(enlaceWhatsapp('14155552671', 'a')).toBe('https://wa.me/14155552671?text=a');
});

test('arma el evento del calendario en UTC', () => {
  const texto = calendario(
    {
      barbero: 'Santiago',
      servicio: 'Corte, barba',
      inicio_utc: '2026-12-29T20:00:00Z',
      duracion_min: 30,
    },
    'El Corte',
    'https://parceflow.com/c#abc',
  );
  expect(texto).toContain('BEGIN:VEVENT\r\n');
  expect(texto).toContain('DTSTART:20261229T200000Z\r\n');
  expect(texto).toContain('DTEND:20261229T203000Z\r\n');
  expect(texto).toContain('SUMMARY:Corte\\, barba en El Corte\r\n');
  expect(texto).toContain(
    'DESCRIPTION:Con Santiago\\nConfirma o cancela: https://parceflow.com/c#abc\r\n',
  );
});
