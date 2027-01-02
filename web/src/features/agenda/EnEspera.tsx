import { useEffect, useRef } from 'react';
import type { EnEsperaFila, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Mensaje } from '../../componentes/Mensaje';
import { mensajeEspera } from './mensajes';

interface Props {
  barberia: PanelBarberia;
  fecha: string;
  /** Cambia cuando la agenda se pone al día: la lista también. */
  version: unknown;
  avisar: (aviso: string) => void;
}

export function EnEspera({ barberia, fecha, version, avisar }: Props) {
  const [lista, , recargar] = useRecurso<EnEsperaFila[]>(
    `/barberias/${barberia.id}/espera?fecha=${fecha}`,
  );
  const { enviar, enviando, error } = useEnvio();
  const vista = useRef(version);
  useEffect(() => {
    if (vista.current === version) return;
    vista.current = version;
    recargar();
  }, [version, recargar]);

  // Es un añadido: si no llega, la agenda sigue igual.
  if (lista.estado !== 'listo' || lista.datos.length === 0) return null;

  async function quitar(id: string) {
    const hecho = await enviar(`/barberias/${barberia.id}/espera/${id}`, { metodo: 'DELETE' });
    if (!hecho) return;
    avisar('Quitado de la lista');
    recargar();
  }

  return (
    <section className="max-w-md space-y-2">
      <h2 className="text-xl">En espera ({lista.datos.length})</h2>
      <Mensaje error={error} />
      <ul className="space-y-2">
        {lista.datos.map((e) => {
          const whatsapp = mensajeEspera(e, barberia.nombre, fecha, barberia.slug);
          return (
            <li key={e.id} className="rounded-2xl border-2 border-borde bg-superficie p-3">
              <p className="font-bold break-words">{e.nombre}</p>
              <p className="text-sm break-words text-suave">
                {e.servicio} · {e.barbero ?? 'Cualquiera'}
              </p>
              <div className="mt-2 flex gap-2">
                {whatsapp && (
                  <a
                    className="boton-principal flex-1"
                    href={whatsapp}
                    target="_blank"
                    rel="noopener noreferrer"
                  >
                    WhatsApp
                  </a>
                )}
                <button
                  type="button"
                  className="boton flex-1"
                  aria-label={`Quitar a ${e.nombre} de la espera`}
                  disabled={enviando}
                  onClick={() => void quitar(e.id)}
                >
                  Quitar
                </button>
              </div>
            </li>
          );
        })}
      </ul>
    </section>
  );
}
