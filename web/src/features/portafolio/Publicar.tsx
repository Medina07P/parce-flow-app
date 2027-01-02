import { useEffect, useRef, useState, type FormEvent } from 'react';
import { ErrorApi } from '../../api/cliente';
import type { Album } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Mensaje } from '../../componentes/Mensaje';
import { ElegirImagen } from './ElegirImagen';
import { dibujarReducida, reducir } from './reducir';

interface Props {
  ruta: string;
  /** Acaba de confirmar el permiso y falta registrarlo. */
  acepta: boolean;
  hecho: (album: Album) => void;
}

/** Envía el formulario; una imagen que no se pueda reducir se rechaza aquí mismo. */
function usePublicar({ ruta, acepta, hecho }: Props) {
  const { enviar, enviando, error, olvidar } = useEnvio();
  const [ilegible, setIlegible] = useState(false);
  const [preparando, setPreparando] = useState(false);

  async function publicar(campos: Record<string, string>, imagen: ImageBitmap | null) {
    setIlegible(false);
    setPreparando(true);
    const cuerpo = new FormData();
    for (const [nombre, valor] of Object.entries(campos)) {
      if (valor) cuerpo.append(nombre, valor);
    }
    if (acepta) cuerpo.append('acepta', 'si');
    try {
      if (imagen) cuerpo.append('imagen', await reducir(imagen), 'foto.jpg');
    } catch {
      setIlegible(true);
      setPreparando(false);
      return;
    }
    const album = await enviar<Album>(ruta, { metodo: 'POST', cuerpo });
    setPreparando(false);
    if (album) hecho(album);
  }

  return {
    publicar,
    enviando: enviando || preparando,
    error: ilegible ? new ErrorApi('imagen_no_valida') : error,
    olvidar: () => {
      olvidar();
      setIlegible(false);
    },
    rechazar: () => setIlegible(true),
  };
}

function Previa({ imagen }: { imagen: ImageBitmap }) {
  const lienzo = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    if (lienzo.current) dibujarReducida(lienzo.current, imagen);
  }, [imagen]);
  return (
    <canvas
      ref={lienzo}
      role="img"
      aria-label="Así se verá la foto"
      className="bg-borde mx-auto block max-h-96 max-w-full rounded-3xl"
    />
  );
}

function CampoTexto({ valor, cambiar }: { valor: string; cambiar: (valor: string) => void }) {
  return (
    <label className="block font-bold">
      Texto (opcional)
      <input
        className="campo mt-1"
        maxLength={80}
        placeholder="Degradado medio"
        value={valor}
        onChange={(e) => cambiar(e.target.value)}
      />
    </label>
  );
}

export function PublicarFoto({ inicial, ...props }: Props & { inicial: ImageBitmap | null }) {
  const [imagen, setImagen] = useState(inicial);
  const [texto, setTexto] = useState('');
  const { publicar, enviando, error, olvidar, rechazar } = usePublicar(props);
  const elegida = (nueva: ImageBitmap) => {
    olvidar();
    setImagen(nueva);
  };

  return (
    <form
      className="space-y-4"
      onSubmit={(e) => {
        e.preventDefault();
        if (imagen) void publicar({ texto }, imagen);
      }}
    >
      <h1 className="text-3xl">Nueva foto</h1>
      {imagen && <Previa imagen={imagen} />}
      <div className="flex justify-center">
        <ElegirImagen
          texto={imagen ? 'Elegir otra' : 'Elegir foto'}
          elegida={elegida}
          ilegible={rechazar}
        />
      </div>
      <CampoTexto valor={texto} cambiar={setTexto} />
      <Mensaje error={error} />
      <button type="submit" className="boton-principal w-full" disabled={!imagen || enviando}>
        Publicar foto
      </button>
    </form>
  );
}

export function PublicarVideo(props: Props) {
  const [enlace, setEnlace] = useState('');
  const [texto, setTexto] = useState('');
  const [portada, setPortada] = useState<ImageBitmap | null>(null);
  const { publicar, enviando, error, olvidar, rechazar } = usePublicar(props);
  const [sinPortada, setSinPortada] = useState(false);

  // Instagram y Facebook no la entregan nunca: se pide sin preguntarle al servidor.
  const sinEntrega = /^\s*https:\/\/((www|m)\.)?instagram\.com\/./i.test(enlace)
    ? 'Instagram'
    : /^\s*https:\/\/(((www|m)\.)?facebook\.com|fb\.watch)\/./i.test(enlace)
      ? 'Facebook'
      : null;
  if (error?.codigo === 'portada_requerida' && !sinPortada) setSinPortada(true);
  const pidePortada = sinEntrega !== null || sinPortada;

  function cambiarEnlace(valor: string) {
    setEnlace(valor);
    setPortada(null);
    setSinPortada(false);
    olvidar();
  }

  function enviar(evento: FormEvent) {
    evento.preventDefault();
    void publicar({ enlace: enlace.trim(), texto }, portada);
  }

  return (
    <form className="space-y-4" onSubmit={enviar} noValidate>
      <h1 className="text-3xl">Agregar video</h1>
      <label className="block font-bold">
        Enlace del video
        <input
          className="campo mt-1"
          type="url"
          inputMode="url"
          maxLength={200}
          placeholder="Pega aquí el enlace"
          aria-invalid={error?.codigo === 'enlace_no_valido' || undefined}
          value={enlace}
          onChange={(e) => cambiarEnlace(e.target.value)}
        />
      </label>
      <p className="text-suave text-sm">
        De YouTube, TikTok, Instagram, Facebook o Drive. En Drive pega el enlace de un archivo (foto
        o video), no de una carpeta, compartido con «cualquiera con el enlace».
      </p>
      {pidePortada && (
        <div className="space-y-3">
          <p>
            {sinEntrega ? `${sinEntrega} no entrega la portada.` : 'No pudimos traer la portada.'}{' '}
            Sube una imagen, por ejemplo una captura del video.
          </p>
          {portada && <Previa imagen={portada} />}
          <div className="flex justify-center">
            <ElegirImagen
              texto="Elegir portada"
              elegida={(nueva) => {
                olvidar();
                setPortada(nueva);
              }}
              ilegible={rechazar}
            />
          </div>
        </div>
      )}
      <CampoTexto valor={texto} cambiar={setTexto} />
      {error?.codigo !== 'portada_requerida' && <Mensaje error={error} />}
      <button
        type="submit"
        className="boton-principal w-full"
        disabled={enviando || !enlace.trim() || (pidePortada && !portada)}
      >
        {enviando && !portada ? 'Buscando la portada…' : 'Publicar video'}
      </button>
    </form>
  );
}
