import { useState } from 'react';
import { ErrorApi } from '../../api/cliente';
import type { MiPaginaDatos } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Mensaje } from '../../componentes/Mensaje';
import type { Salida } from '../equipo/foto';
import { Recorte } from '../equipo/Recorte';
import { ElegirImagen } from '../portafolio/ElegirImagen';

export interface Clase {
  cual: 'logo' | 'portada';
  titulo: string;
  este: string;
  salida: Salida;
  /** Cómo se ve ya guardada. */
  marco: string;
  guardada: string;
  quitada: string;
  sinElla?: string;
}

export const LOGO: Clase = {
  cual: 'logo',
  titulo: 'Logo',
  este: 'este logo',
  salida: { ancho: 512, alto: 512 },
  marco: 'size-24 rounded-2xl',
  guardada: 'Logo guardado.',
  quitada: 'Logo quitado',
  sinElla: 'Sin logo, tus clientes ven las iniciales.',
};

export const PORTADA: Clase = {
  cual: 'portada',
  titulo: 'Foto de portada',
  este: 'esta portada',
  salida: { ancho: 1280, alto: 720 },
  marco: 'aspect-video w-full rounded-2xl',
  guardada: 'Portada guardada.',
  quitada: 'Portada quitada',
};

interface Props {
  clase: Clase;
  ruta: string;
  url: string | null | undefined;
  cambio: (pagina: MiPaginaDatos, aviso: string) => void;
}

/** El logo o la portada: se ve, se cambia y se quita sin guardar el resto. */
export function Imagen({ clase, ruta, url, cambio }: Props) {
  const { cual, titulo, este, salida, marco, guardada, quitada, sinElla } = clase;
  const { enviar, enviando, error } = useEnvio();
  const [elegida, setElegida] = useState<ImageBitmap | null>(null);
  const [ilegible, setIlegible] = useState(false);

  async function mandar(foto: Blob | null) {
    const pagina = await enviar<MiPaginaDatos>(`${ruta}/${cual}`, {
      metodo: foto ? 'PUT' : 'DELETE',
      cuerpo: foto ?? undefined,
    });
    if (!pagina) return;
    setElegida(null);
    cambio(pagina, foto ? guardada : quitada);
  }

  return (
    <fieldset className="space-y-2">
      <legend className="font-bold">{titulo}</legend>
      {elegida ? (
        <Recorte
          imagen={elegida}
          salida={salida}
          titulo={`Ajusta ${cual === 'logo' ? 'el logo' : 'la portada'}`}
          boton={`Usar ${este}`}
          enviando={enviando}
          usar={(foto) => void mandar(foto)}
          cancelar={() => setElegida(null)}
        />
      ) : (
        <>
          {url && (
            <img
              src={url}
              alt={cual === 'logo' ? 'Tu logo' : 'Tu portada'}
              className={`border-2 border-borde object-cover ${marco}`}
            />
          )}
          {!url && sinElla && <p className="text-sm text-suave">{sinElla}</p>}
          <div className="flex flex-wrap gap-2">
            <ElegirImagen
              texto={url ? `Cambiar ${cual}` : `Subir ${cual}`}
              elegida={(imagen) => {
                setIlegible(false);
                setElegida(imagen);
              }}
              ilegible={() => setIlegible(true)}
            />
            {url && (
              <button
                type="button"
                className="boton"
                disabled={enviando}
                onClick={() => void mandar(null)}
              >
                Quitar {cual}
              </button>
            )}
          </div>
        </>
      )}
      <Mensaje error={ilegible ? new ErrorApi('imagen_no_valida') : error} />
    </fieldset>
  );
}
