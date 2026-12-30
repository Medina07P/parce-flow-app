import { afterEach, expect, test, vi } from 'vitest';
import { areaDeRecorte, exportarFoto } from './foto';

test('recorta un cuadrado centrado, más pequeño al acercar', () => {
  expect(areaDeRecorte(800, 600, 1)).toEqual({ x: 100, y: 0, ancho: 600, alto: 600 });
  expect(areaDeRecorte(1000, 2000, 1)).toEqual({ x: 0, y: 500, ancho: 1000, alto: 1000 });
  expect(areaDeRecorte(800, 600, 2)).toEqual({ x: 250, y: 150, ancho: 300, alto: 300 });
});

test('recorta a 16:9 para la portada', () => {
  expect(areaDeRecorte(4000, 3000, 1, 16 / 9)).toEqual({ x: 0, y: 375, ancho: 4000, alto: 2250 });
  expect(areaDeRecorte(1600, 500, 1, 16 / 9).alto).toBe(500);
});

afterEach(() => vi.restoreAllMocks());

test('baja la calidad hasta que la imagen quepa', async () => {
  const pedidas: number[] = [];
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null);
  vi.spyOn(HTMLCanvasElement.prototype, 'toBlob').mockImplementation((listo, _tipo, calidad) => {
    pedidas.push(calidad as number);
    listo(new Blob([new Uint8Array(calidad! > 0.7 ? 600_000 : 1000)]));
  });
  const imagen = { width: 4000, height: 3000 } as ImageBitmap;
  const foto = await exportarFoto(imagen, 1, { ancho: 1280, alto: 720 });
  expect(foto.size).toBe(1000);
  expect(pedidas.map((c) => c.toFixed(2))).toEqual(['0.85', '0.75', '0.65']);
});
