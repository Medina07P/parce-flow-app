import { useEffect, useState } from 'react';
import { pedirImagen } from '../api/cliente';
import { useSesion } from '../sesion/contexto';

/** Guarda el sitio mientras llega; si no carga (sin señal o sin permiso), queda el hueco. */
export function FotoPrivada({
  ruta,
  alt,
  className = '',
}: {
  ruta: string;
  alt: string;
  className?: string;
}) {
  const { auth } = useSesion();
  const [url, setUrl] = useState<string>();
  useEffect(() => {
    let vigente = true;
    let creada: string | undefined;
    auth
      .token()
      .then((token) => pedirImagen(ruta, token))
      .then((imagen) => {
        if (!vigente) return;
        creada = URL.createObjectURL(imagen);
        setUrl(creada);
      })
      .catch(() => {});
    return () => {
      vigente = false;
      if (creada) URL.revokeObjectURL(creada);
    };
  }, [auth, ruta]);
  return url ? (
    <img src={url} alt={alt} className={`object-cover ${className}`} />
  ) : (
    <span role="img" aria-label={alt} className={`block bg-superficie-2 ${className}`} />
  );
}
