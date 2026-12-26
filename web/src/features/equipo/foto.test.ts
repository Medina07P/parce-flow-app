import { expect, test } from 'vitest';
import { areaDeRecorte } from './foto';

test('recorta un cuadrado centrado, más pequeño al acercar', () => {
  expect(areaDeRecorte(800, 600, 1)).toEqual({ x: 100, y: 0, lado: 600 });
  expect(areaDeRecorte(600, 800, 1)).toEqual({ x: 0, y: 100, lado: 600 });
  expect(areaDeRecorte(500, 500, 1)).toEqual({ x: 0, y: 0, lado: 500 });
  expect(areaDeRecorte(800, 600, 2)).toEqual({ x: 250, y: 150, lado: 300 });
});
