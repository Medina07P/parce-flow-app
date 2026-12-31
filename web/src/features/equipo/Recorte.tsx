import { useEffect, useRef, useState } from 'react';
import { dibujar, exportarFoto, type Salida } from './foto';

interface Props {
  imagen: ImageBitmap;
  salida?: Salida;
  titulo?: string;
  boton?: string;
  enviando: boolean;
  usar: (foto: Blob) => void;
  cancelar: () => void;
}

/** Deja acercar y centrar antes de subir: se envía justo lo que se ve. */
export function Recorte({
  imagen,
  salida,
  titulo = 'Ajusta la foto',
  boton = 'Usar esta foto',
  enviando,
  usar,
  cancelar,
}: Props) {
  const lienzo = useRef<HTMLCanvasElement>(null);
  const [zoom, setZoom] = useState(1);
  useEffect(() => {
    if (lienzo.current) dibujar(lienzo.current, imagen, zoom, salida);
  }, [imagen, zoom, salida]);

  return (
    <div className="space-y-3">
      <h2 className="text-xl">{titulo}</h2>
      <canvas
        ref={lienzo}
        role="img"
        aria-label="Así se verá la foto"
        className="w-full rounded-3xl bg-borde"
        style={{ aspectRatio: salida ? salida.ancho / salida.alto : 1 }}
      />
      <label className="block font-bold">
        Acercar
        <input
          type="range"
          min="1"
          max="2"
          step="0.05"
          value={zoom}
          onChange={(e) => setZoom(Number(e.target.value))}
          className="accent-acento min-h-11 w-full"
        />
      </label>
      <button
        type="button"
        className="boton-principal w-full"
        disabled={enviando}
        onClick={() => void exportarFoto(imagen, zoom, salida).then(usar)}
      >
        {boton}
      </button>
      <button type="button" className="boton w-full" onClick={cancelar}>
        Cancelar
      </button>
    </div>
  );
}
