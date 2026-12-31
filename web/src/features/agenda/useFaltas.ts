import { useEffect, useState } from 'react';
import { pedir } from '../../api/cliente';
import type { Faltas } from '../../api/tipos';
import { useSesion } from '../../sesion/contexto';
import { celularValido } from './textos';

/** Cuántas veces ha faltado el cliente de ese celular. Sin señal no avisa nada. */
export function useFaltas(barberia: string, celular: string): number {
  const { auth } = useSesion();
  const numero = celular.replace(/[\s()-]/g, '');
  const [visto, setVisto] = useState({ numero: '', faltas: 0 });

  useEffect(() => {
    if (!celularValido(numero)) return;
    let vigente = true;
    auth
      .token()
      .then((token) =>
        pedir<Faltas>(`/barberias/${barberia}/clientes/inasistencias`, token, {
          metodo: 'POST',
          cuerpo: { celular: numero },
          espera: 8000,
        }),
      )
      .then(
        ({ inasistencias }) => {
          if (vigente) setVisto({ numero, faltas: inasistencias });
        },
        // Es solo un aviso: si no llega, se agenda igual.
        () => {},
      );
    return () => {
      vigente = false;
    };
  }, [auth, barberia, numero]);

  return visto.numero === numero ? visto.faltas : 0;
}
