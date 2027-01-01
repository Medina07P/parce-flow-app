import { useEffect, useState } from 'react';
import { pedir } from '../../api/cliente';
import type { ClienteSugerido } from '../../api/tipos';
import { useSesion } from '../../sesion/contexto';

const ESPERA = 300;

/** Los clientes que coinciden con lo escrito. Sin texto, sin señal o si falla, ninguno. */
export function useSugeridos(barberia: string, escrito: string): ClienteSugerido[] {
  const { auth } = useSesion();
  const texto = escrito.trim();
  const [visto, setVisto] = useState<{ texto: string; lista: ClienteSugerido[] }>({
    texto: '',
    lista: [],
  });

  useEffect(() => {
    if (texto.length < 3 || !navigator.onLine) return;
    let vigente = true;
    const reloj = setTimeout(() => {
      auth
        .token()
        .then((token) =>
          pedir<ClienteSugerido[]>(`/barberias/${barberia}/clientes/buscar`, token, {
            metodo: 'POST',
            cuerpo: { texto },
            espera: 8000,
          }),
        )
        .then(
          (lista) => {
            if (vigente) setVisto({ texto, lista });
          },
          () => {},
        );
    }, ESPERA);
    return () => {
      vigente = false;
      clearTimeout(reloj);
    };
  }, [auth, barberia, texto]);

  return visto.texto === texto ? visto.lista : [];
}
