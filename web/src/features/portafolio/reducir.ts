const LADO = 1080;
const MAXIMO = 512_000;

export function medidas(ancho: number, alto: number) {
  const escala = Math.min(1, LADO / Math.max(ancho, alto));
  return { ancho: Math.round(ancho * escala), alto: Math.round(alto * escala) };
}

export function dibujarReducida(lienzo: HTMLCanvasElement, imagen: ImageBitmap) {
  const { ancho, alto } = medidas(imagen.width, imagen.height);
  lienzo.width = ancho;
  lienzo.height = alto;
  lienzo.getContext('2d')?.drawImage(imagen, 0, 0, ancho, alto);
}

/** JPEG de 1080 px de lado mayor; baja la calidad hasta que quepa. */
export async function reducir(imagen: ImageBitmap): Promise<Blob> {
  const lienzo = document.createElement('canvas');
  dibujarReducida(lienzo, imagen);
  for (const calidad of [0.85, 0.7, 0.55, 0.4]) {
    const foto = await new Promise<Blob | null>((listo) =>
      lienzo.toBlob(listo, 'image/jpeg', calidad),
    );
    if (foto && foto.size <= MAXIMO) return foto;
  }
  throw new Error('no cabe');
}
