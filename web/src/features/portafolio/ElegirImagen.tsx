import { Camera } from 'lucide-react';
import type { ChangeEvent } from 'react';

interface Props {
  texto: string;
  principal?: boolean;
  elegida: (imagen: ImageBitmap) => void;
  ilegible: () => void;
}

/** Abre la cámara o la galería y entrega la imagen ya leída. */
export function ElegirImagen({ texto, principal, elegida, ilegible }: Props) {
  async function leer(evento: ChangeEvent<HTMLInputElement>) {
    const archivo = evento.target.files?.[0];
    evento.target.value = '';
    if (!archivo) return;
    try {
      elegida(await createImageBitmap(archivo));
    } catch {
      ilegible();
    }
  }

  return (
    <label
      className={`${principal ? 'boton-principal' : 'boton'} has-focus-visible:outline-acento relative has-focus-visible:outline-3`}
    >
      <Camera aria-hidden size={18} />
      {texto}
      <input
        type="file"
        accept="image/jpeg,image/png,image/webp"
        className="absolute inset-0 cursor-pointer opacity-0"
        onChange={(e) => void leer(e)}
      />
    </label>
  );
}
