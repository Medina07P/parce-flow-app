const CUADRADA = { ancho: 512, alto: 512 };
/** Lo más que la API acepta. */
const MAX_BYTES = 512_000;

export interface Salida {
  ancho: number;
  alto: number;
}

/** El rectángulo centrado que se conserva; acercar lo hace más pequeño. */
export function areaDeRecorte(ancho: number, alto: number, zoom: number, proporcion = 1) {
  const cabeElAncho = Math.min(ancho, alto * proporcion) / zoom;
  const recorte = { ancho: cabeElAncho, alto: cabeElAncho / proporcion };
  return { x: (ancho - recorte.ancho) / 2, y: (alto - recorte.alto) / 2, ...recorte };
}

export function dibujar(
  lienzo: HTMLCanvasElement,
  imagen: ImageBitmap,
  zoom: number,
  salida: Salida = CUADRADA,
) {
  lienzo.width = salida.ancho;
  lienzo.height = salida.alto;
  const a = areaDeRecorte(imagen.width, imagen.height, zoom, salida.ancho / salida.alto);
  lienzo
    .getContext('2d')
    ?.drawImage(imagen, a.x, a.y, a.ancho, a.alto, 0, 0, salida.ancho, salida.alto);
}

const comoJpeg = (lienzo: HTMLCanvasElement, calidad: number) =>
  new Promise<Blob>((listo, fallo) =>
    lienzo.toBlob(
      (foto) => (foto ? listo(foto) : fallo(new Error('sin foto'))),
      'image/jpeg',
      calidad,
    ),
  );

/** JPEG del tamaño pedido. Si pesa demasiado, se baja la calidad hasta que quepa. */
export async function exportarFoto(imagen: ImageBitmap, zoom: number, salida: Salida = CUADRADA) {
  const lienzo = document.createElement('canvas');
  dibujar(lienzo, imagen, zoom, salida);
  let calidad = 0.85;
  let foto = await comoJpeg(lienzo, calidad);
  while (foto.size > MAX_BYTES && calidad > 0.3) {
    calidad -= 0.1;
    foto = await comoJpeg(lienzo, calidad);
  }
  return foto;
}
