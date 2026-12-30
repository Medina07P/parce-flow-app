import { afterEach, expect, test, vi } from 'vitest';
import { medidas, reducir } from './reducir';

afterEach(() => vi.restoreAllMocks());

test('deja el lado mayor en 1080 y no agranda', () => {
  expect(medidas(4000, 3000)).toEqual({ ancho: 1080, alto: 810 });
  expect(medidas(1500, 3000)).toEqual({ ancho: 540, alto: 1080 });
  expect(medidas(800, 600)).toEqual({ ancho: 800, alto: 600 });
});

/** Cada intento de `toBlob` devuelve el siguiente tamaño. */
function lienzoQuePesa(...pesos: number[]) {
  vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue({
    drawImage: vi.fn(),
  } as never);
  const calidades: unknown[] = [];
  vi.spyOn(HTMLCanvasElement.prototype, 'toBlob').mockImplementation((listo, tipo, calidad) => {
    calidades.push(calidad);
    listo(new Blob([new Uint8Array(pesos.shift() ?? 0)], { type: tipo }));
  });
  return calidades;
}

const imagen = { width: 2000, height: 2000 } as ImageBitmap;

test('baja la calidad hasta que la foto quepa', async () => {
  const calidades = lienzoQuePesa(900_000, 600_000, 500_000);
  const foto = await reducir(imagen);
  expect(foto.size).toBe(500_000);
  expect(foto.type).toBe('image/jpeg');
  expect(calidades).toEqual([0.85, 0.7, 0.55]);
});

test('si no cabe ni con la menor calidad, falla', async () => {
  lienzoQuePesa(900_000, 900_000, 900_000, 900_000);
  await expect(reducir(imagen)).rejects.toThrow('no cabe');
});
