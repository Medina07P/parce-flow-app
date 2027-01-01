import { CircleAlert } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { Navigate } from 'react-router';
import type { PanelBarberia, ProgramaFidelidad, Servicio } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Interruptor, Opcion } from '../../componentes/campos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';

const CORTES = Array.from({ length: 19 }, (_, i) => i + 2);
const MESES = [1, 2, 3, 6, 12, 24];

export function Fidelidad() {
  return (
    <ConBarberia>
      {(barberia) =>
        barberia.rol === 'dueno' ? (
          <Traer barberia={barberia} />
        ) : (
          <Navigate to={`/b/${barberia.slug}/panel`} replace />
        )
      }
    </ConBarberia>
  );
}

function Traer({ barberia }: { barberia: PanelBarberia }) {
  const base = `/barberias/${barberia.id}`;
  const [programa, reintentar] = useRecurso<ProgramaFidelidad>(`${base}/fidelidad`);
  const [servicios, otraVez] = useRecurso<Servicio[]>(`${base}/servicios`);
  if (programa.estado === 'error') {
    return <AvisoError codigo={programa.codigo} reintentar={reintentar} />;
  }
  if (servicios.estado === 'error') {
    return <AvisoError codigo={servicios.codigo} reintentar={otraVez} />;
  }
  if (programa.estado === 'cargando' || servicios.estado === 'cargando') return <Cargando />;
  return (
    <Formulario
      barberia={barberia}
      inicial={programa.datos}
      servicios={servicios.datos.filter((s) => s.activo || programa.datos.servicios.includes(s.id))}
    />
  );
}

function Formulario({
  barberia,
  inicial,
  servicios,
}: {
  barberia: PanelBarberia;
  inicial: ProgramaFidelidad;
  servicios: Servicio[];
}) {
  const { enviar, enviando, error } = useEnvio();
  const [datos, setDatos] = useState(inicial);
  const [aviso, setAviso] = useState('');
  const [intentado, setIntentado] = useState(false);
  const cumple = datos.cumple ?? null;
  const faltanServicios =
    (datos.activo || cumple?.descuento != null) && datos.servicios.length === 0;

  function cambiar(cambio: Partial<ProgramaFidelidad>) {
    setAviso('');
    setDatos((d) => ({ ...d, ...cambio }));
  }

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    setAviso('');
    setIntentado(true);
    if (faltanServicios) return;
    const guardado = await enviar<ProgramaFidelidad>(`/barberias/${barberia.id}/fidelidad`, {
      metodo: 'PUT',
      cuerpo: datos,
    });
    if (guardado) {
      setDatos(guardado);
      setAviso('Programa guardado.');
    }
  }

  const marcar = (id: string, si: boolean) =>
    cambiar({
      servicios: si ? [...datos.servicios, id] : datos.servicios.filter((s) => s !== id),
    });

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      <h1 className="text-3xl">Fidelidad y cumpleaños</h1>
      <form className="space-y-4" onSubmit={(e) => void guardar(e)}>
        <Interruptor
          titulo="Programa de fidelidad"
          ayuda="Cada cita atendida suma. Al completar la cuenta, el cliente gana un descuento."
          activo={datos.activo}
          cambiar={(activo) => cambiar({ activo })}
        />
        <label className="block font-bold">
          Cortes para ganar el premio
          <select
            className="campo mt-1"
            value={datos.cortes}
            onChange={(e) => cambiar({ cortes: Number(e.target.value) })}
          >
            {CORTES.map((n) => (
              <option key={n} value={n}>
                {n}
              </option>
            ))}
          </select>
        </label>
        <label className="block font-bold">
          Descuento del premio (%)
          <input
            className="campo mt-1 aria-invalid:border-peligro"
            type="number"
            inputMode="numeric"
            min={1}
            max={100}
            required
            aria-invalid={error?.campo === 'descuento' || undefined}
            value={datos.descuento || ''}
            onChange={(e) => cambiar({ descuento: Number(e.target.value) })}
          />
        </label>
        <fieldset>
          <legend className="font-bold">Servicios que participan</legend>
          <p className="text-sm text-suave">
            Solo estos suman, y los descuentos (de premio y de cumpleaños) se aplican sobre uno de
            ellos.
          </p>
          <div className="mt-1 flex flex-wrap gap-2">
            {servicios.map((s) => (
              <Opcion
                key={s.id}
                type="checkbox"
                checked={datos.servicios.includes(s.id)}
                onChange={(e) => marcar(s.id, e.target.checked)}
              >
                {s.nombre}
              </Opcion>
            ))}
          </div>
          {intentado && faltanServicios && (
            <p role="alert" className="mt-2 flex gap-2 font-medium text-peligro">
              <CircleAlert aria-hidden size={18} className="mt-1 shrink-0" />
              Marca al menos un servicio.
            </p>
          )}
        </fieldset>
        <label className="block font-bold">
          Reiniciar la tarjeta si no vuelve en
          <select
            className="campo mt-1"
            value={datos.reinicio_meses ?? ''}
            onChange={(e) => cambiar({ reinicio_meses: Number(e.target.value) || null })}
          >
            <option value="">Nunca</option>
            {[...new Set([...MESES, ...(inicial.reinicio_meses ? [inicial.reinicio_meses] : [])])]
              .sort((a, b) => a - b)
              .map((m) => (
                <option key={m} value={m}>
                  {m === 1 ? '1 mes' : `${m} meses`}
                </option>
              ))}
          </select>
        </label>
        <Interruptor
          titulo="Cortesía de cumpleaños"
          ayuda="Vale 3 días antes y 3 después, una vez al año."
          activo={cumple !== null}
          cambiar={(si) => cambiar({ cumple: si ? { descuento: 10, texto: null } : null })}
        />
        {cumple && (
          <fieldset className="space-y-2">
            <legend className="font-bold">Qué le das</legend>
            <div className="flex flex-wrap gap-2">
              <Opcion
                type="radio"
                name="cortesia"
                checked={cumple.texto == null}
                onChange={() => cambiar({ cumple: { descuento: 10, texto: null } })}
              >
                Descuento
              </Opcion>
              <Opcion
                type="radio"
                name="cortesia"
                checked={cumple.texto != null}
                onChange={() => cambiar({ cumple: { descuento: null, texto: '' } })}
              >
                Otra cosa
              </Opcion>
            </div>
            {cumple.texto == null ? (
              <label className="block font-bold">
                Descuento de cumpleaños (%)
                <input
                  className="campo mt-1"
                  type="number"
                  inputMode="numeric"
                  min={1}
                  max={100}
                  required
                  value={cumple.descuento || ''}
                  onChange={(e) =>
                    cambiar({ cumple: { descuento: Number(e.target.value), texto: null } })
                  }
                />
              </label>
            ) : (
              <input
                aria-label="Qué le das"
                className="campo"
                maxLength={80}
                required
                value={cumple.texto}
                onChange={(e) => cambiar({ cumple: { descuento: null, texto: e.target.value } })}
              />
            )}
          </fieldset>
        )}
        <Mensaje error={error} />
        <Hecho aviso={aviso} />
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          Guardar programa
        </button>
      </form>
    </section>
  );
}
