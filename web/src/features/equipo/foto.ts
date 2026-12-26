const LADO_FINAL = 512;

/** El cuadrado centrado que se conserva; acercar lo hace más pequeño. */
export function areaDeRecorte(ancho: number, alto: number, zoom: number) {
  const lado = Math.min(ancho, alto) / zoom;
  return { x: (ancho - lado) / 2, y: (alto - lado) / 2, lado };
}

export function dibujar(lienzo: HTMLCanvasElement, imagen: ImageBitmap, zoom: number) {
  lienzo.width = lienzo.height = LADO_FINAL;
  const { x, y, lado } = areaDeRecorte(imagen.width, imagen.height, zoom);
  lienzo.getContext('2d')?.drawImage(imagen, x, y, lado, lado, 0, 0, LADO_FINAL, LADO_FINAL);
}

/** JPEG cuadrado de 512 px: pesa poco y la API lo acepta. */
export function exportarFoto(imagen: ImageBitmap, zoom: number): Promise<Blob> {
  const lienzo = document.createElement('canvas');
  dibujar(lienzo, imagen, zoom);
  return new Promise((listo, fallo) =>
    lienzo.toBlob((foto) => (foto ? listo(foto) : fallo(new Error('sin foto'))), 'image/jpeg', 0.85),
  );
}
