import { useCallback, useState } from 'react';
import type { PermisosBarbero as Permisos } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { Tostada } from '../../componentes/Tostada';

const OPCIONES = [
  ['confirmar', 'Confirmar y cancelar sus citas', 'También ve sus solicitudes.'],
  ['ver_celular', 'Ver el celular y escribir por WhatsApp', 'Solo de los clientes de sus citas.'],
  ['agendar', 'Agendar y mover sus citas', 'Solo en su propia agenda.'],
] as const;

/** Lo que un barbero con acceso puede hacer con sus citas. Cada toque se guarda. */
export function PermisosBarbero({ ruta }: { ruta: string }) {
  const [permisos, reintentar] = useRecurso<Permisos>(`${ruta}/permisos`);
  const { enviar, enviando, error } = useEnvio();
  const [guardados, setGuardados] = useState<Permisos | null>(null);
  const [aviso, setAviso] = useState('');
  const quitarAviso = useCallback(() => setAviso(''), []);

  async function cambiar(cambio: Permisos) {
    const quedo = await enviar<Permisos>(`${ruta}/permisos`, { metodo: 'PUT', cuerpo: cambio });
    if (!quedo) return;
    setGuardados(quedo);
    setAviso('Permiso guardado');
  }

  return (
    <section aria-label="Permisos" className="space-y-3 border-t-2 border-borde pt-5">
      <h2 className="text-xl">Permisos</h2>
      <p className="text-suave">Siempre ve sus citas y marca si el cliente asistió.</p>
      {permisos.estado === 'error' ? (
        <AvisoError codigo={permisos.codigo} reintentar={reintentar} />
      ) : permisos.estado === 'cargando' ? (
        <Cargando />
      ) : (
        OPCIONES.map(([clave, titulo, detalle]) => {
          const actuales = guardados ?? permisos.datos;
          return (
            <label
              key={clave}
              className="flex min-h-14 cursor-pointer items-center justify-between gap-3 font-bold"
            >
              <span className="min-w-0">
                {titulo}
                <span className="block text-sm font-normal text-suave">{detalle}</span>
              </span>
              <input
                type="checkbox"
                role="switch"
                className="interruptor"
                checked={actuales[clave]}
                disabled={enviando}
                onChange={(e) => void cambiar({ ...actuales, [clave]: e.target.checked })}
              />
            </label>
          );
        })
      )}
      <p className="text-sm text-suave">Se guarda al activarlo y vale de inmediato.</p>
      <Mensaje error={error} />
      <Tostada aviso={aviso} quitar={quitarAviso} />
    </section>
  );
}
