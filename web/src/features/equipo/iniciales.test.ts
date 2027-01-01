import { expect, test } from 'vitest';
import { iniciales } from './iniciales';

test('las iniciales saltan las partículas', () => {
  expect(iniciales('Barbero de Prueba')).toBe('BP');
  expect(iniciales('La Esquina')).toBe('LE');
  expect(iniciales('Santi')).toBe('SA');
});
