import { Check } from 'lucide-react';
import { useCallback, useState } from 'react';
import type { CitaAgenda, DiaAgenda, EstadoCita, PanelBarberia } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { Tostada } from '../../componentes/Tostada';
import { hora12 } from '../horario/horas';
import { ConBarberia } from '../panel/ConBarberia';
import { ConfirmarCancelar } from './ConfirmarCancelar';
import { InsigniaFaltas } from './InsigniaCita';
import { SinSenal } from './SinSenal';
import { tituloDia } from './textos';
import { useCambiarCita } from './useCambiarCita';
import { useSenal } from './useSenal';

export function Solicitudes() {
  return <ConBarberia>{(barberia) => <Lista barberia={barberia} />}</ConBarberia>;
}

function Lista({ barberia }: { barberia: PanelBarberia }) {
  const [lista, reintentar, recargar] = useRecurso<CitaAgenda[]>(
    `/barberias/${barberia.id}/solicitudes`,
  );
  // De la agenda salen el «hoy» de la barbería y los nombres de los barberos.
  const [dia, repetirDia] = useRecurso<DiaAgenda>(`/barberias/${barberia.id}/agenda`);
  const { cambiar, enviando, error, olvidar } = useCambiarCita(barberia.id);
  const [cancelando, setCancelando] = useState<CitaAgenda | null>(null);
  const [aviso, setAviso] = useState('');
  const quitarAviso = useCallback(() => setAviso(''), []);
  const sinSenal = useSenal(barberia.id, recargar);

  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  if (dia.estado === 'error') return <AvisoError codigo={dia.codigo} reintentar={repetirDia} />;
  if (lista.estado === 'cargando' || dia.estado === 'cargando') return <Cargando />;
  const { hoy, rol, barberos } = dia.datos;

  const pasar = (cita: CitaAgenda, hacia: EstadoCita) =>
    void cambiar(cita, hacia, (fallo) => {
      if (fallo.codigo !== 'cita_cambio') return;
      setCancelando(null);
      recargar();
    }).then((hecho) => {
      if (!hecho) return;
      setCancelando(null);
      setAviso(hecho);
      recargar();
    });
  const cerrar = () => {
    olvidar();
    setCancelando(null);
  };

  return (
    <section className="space-y-3">
      <h1 className="text-2xl">Solicitudes</h1>
      <p className="text-suave">Citas que esperan tu confirmación.</p>
      {sinSenal && <SinSenal actualizar={reintentar} />}
      {!cancelando && <Mensaje error={error} />}
      {lista.datos.length === 0 ? (
        <p className="pt-4">No hay solicitudes pendientes.</p>
      ) : (
        <ul className="space-y-2">
          {lista.datos.map((cita) => {
            const barbero = barberos.find((b) => b.id === cita.barbero_id)?.nombre;
            return (
              <li key={cita.id} className="tarjeta space-y-2 p-4">
                <p className="font-bold">{`${tituloDia(cita.fecha, hoy)}, ${hora12(cita.hora)}`}</p>
                <p className="break-words">
                  {`${cita.nombre} ${cita.apellido} · ${cita.servicio}${
                    rol === 'dueno' && barbero ? ` con ${barbero}` : ''
                  }`}
                </p>
                <InsigniaFaltas cita={cita} larga />
                <div className="grid grid-cols-[repeat(auto-fit,minmax(8rem,1fr))] gap-2">
                  <button
                    type="button"
                    className="boton boton-peligro"
                    disabled={enviando}
                    onClick={() => {
                      olvidar();
                      setCancelando(cita);
                    }}
                  >
                    Cancelar
                  </button>
                  <button
                    type="button"
                    className="boton-principal"
                    disabled={enviando}
                    onClick={() => pasar(cita, 'confirmada')}
                  >
                    <Check aria-hidden size={18} />
                    Confirmar
                  </button>
                </div>
              </li>
            );
          })}
        </ul>
      )}
      {cancelando && (
        <ConfirmarCancelar
          cita={cancelando}
          enviando={enviando}
          error={error}
          cerrar={cerrar}
          confirmar={() => pasar(cancelando, 'cancelada')}
        />
      )}
      <Tostada aviso={aviso} quitar={quitarAviso} />
    </section>
  );
}
