import { useState, type FormEvent } from 'react';
import { Navigate } from 'react-router';
import type { AjustesBarberia, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Interruptor, Opcion } from '../../componentes/campos';
import { Hecho } from '../../componentes/Hecho';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { PaginaDeReservas } from './PaginaDeReservas';

const INTERVALOS = [15, 20, 30, 45, 60];
const PLAZOS = [0, 1, 2, 3, 6, 12, 24, 48];
const ANTICIPACIONES = [0, 15, 30, 60, 120, 240, 720, 1440];

/** Las opciones de siempre más la guardada, por si vino de otra parte. */
const conLaGuardada = (opciones: number[], guardada: number) =>
  [...new Set([...opciones, guardada])].sort((a, b) => a - b);

const plazo = (horas: number) =>
  horas === 0 ? 'La hora de la cita' : horas === 1 ? '1 hora antes' : `${horas} horas antes`;

function anticipacion(minutos: number) {
  if (minutos === 0) return 'Sin mínimo';
  if (minutos === 1440) return '1 día';
  if (minutos < 60 || minutos % 60 !== 0) return `${minutos} minutos`;
  return minutos === 60 ? '1 hora' : `${minutos / 60} horas`;
}

export function Ajustes() {
  return <ConBarberia>{(barberia) => <Cargar barberia={barberia} />}</ConBarberia>;
}

function Cargar({ barberia }: { barberia: PanelBarberia }) {
  if (barberia.rol !== 'dueno') return <Navigate to={`/b/${barberia.slug}/panel`} replace />;
  return <Traer barberia={barberia} />;
}

function Traer({ barberia }: { barberia: PanelBarberia }) {
  const [ajustes, reintentar] = useRecurso<AjustesBarberia>(`/barberias/${barberia.id}/ajustes`);
  if (ajustes.estado === 'cargando') return <Cargando />;
  if (ajustes.estado === 'error') {
    return <AvisoError codigo={ajustes.codigo} reintentar={reintentar} />;
  }
  return <Formulario barberia={barberia} inicial={ajustes.datos} />;
}

function Formulario({ barberia, inicial }: { barberia: PanelBarberia; inicial: AjustesBarberia }) {
  const { enviar, enviando, error } = useEnvio();
  const [datos, setDatos] = useState(inicial);
  const [aviso, setAviso] = useState('');

  function cambiar(cambio: Partial<AjustesBarberia>) {
    setAviso('');
    setDatos((d) => ({ ...d, ...cambio }));
  }

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    setAviso('');
    const guardados = await enviar<AjustesBarberia>(`/barberias/${barberia.id}/ajustes`, {
      metodo: 'PATCH',
      cuerpo: datos,
    });
    if (guardados) {
      setDatos(guardados);
      setAviso('Ajustes guardados.');
    }
  }

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/panel`}>{barberia.nombre}</Volver>
      <h1 className="text-3xl">Ajustes</h1>
      <form className="space-y-4" onSubmit={(e) => void guardar(e)}>
        <label className="block font-bold">
          Nombre de la barbería
          <input
            className="campo mt-1 aria-invalid:border-peligro"
            required
            maxLength={80}
            aria-invalid={error?.campo === 'nombre' || undefined}
            value={datos.nombre}
            onChange={(e) => cambiar({ nombre: e.target.value })}
          />
        </label>
        <div>
          <label className="block font-bold">
            WhatsApp
            <input
              className="campo mt-1 aria-invalid:border-peligro"
              type="tel"
              inputMode="tel"
              aria-invalid={error?.campo === 'whatsapp' || undefined}
              aria-describedby="ayuda-whatsapp"
              value={datos.whatsapp ?? ''}
              onChange={(e) => cambiar({ whatsapp: e.target.value })}
            />
          </label>
          <p id="ayuda-whatsapp" className="mt-1 text-sm text-suave">
            Tus clientes te escriben a este número.
          </p>
        </div>
        <fieldset>
          <legend className="font-bold">Una cita puede empezar cada</legend>
          <div className="mt-1 flex flex-wrap gap-2">
            {conLaGuardada(INTERVALOS, inicial.intervalo_min).map((minutos) => (
              <Opcion
                key={minutos}
                type="radio"
                name="intervalo"
                checked={datos.intervalo_min === minutos}
                onChange={() => cambiar({ intervalo_min: minutos })}
              >
                {minutos} min
              </Opcion>
            ))}
          </div>
        </fieldset>
        <Interruptor
          titulo="Confirmar reservas sola"
          ayuda="Si lo apagas, tú apruebas cada reserva."
          activo={datos.confirma_sola}
          cambiar={(confirma_sola) => cambiar({ confirma_sola })}
        />
        <label className="block font-bold">
          El cliente puede cancelar hasta
          <select
            className="campo mt-1"
            value={datos.plazo_cancelacion_h}
            onChange={(e) => cambiar({ plazo_cancelacion_h: Number(e.target.value) })}
          >
            {conLaGuardada(PLAZOS, inicial.plazo_cancelacion_h).map((horas) => (
              <option key={horas} value={horas}>
                {plazo(horas)}
              </option>
            ))}
          </select>
        </label>
        <div>
          <label className="block font-bold">
            Anticipación mínima para reservar
            <select
              className="campo mt-1"
              aria-describedby="ayuda-anticipacion"
              value={datos.anticipacion_min}
              onChange={(e) => cambiar({ anticipacion_min: Number(e.target.value) })}
            >
              {conLaGuardada(ANTICIPACIONES, inicial.anticipacion_min).map((minutos) => (
                <option key={minutos} value={minutos}>
                  {anticipacion(minutos)}
                </option>
              ))}
            </select>
          </label>
          <p id="ayuda-anticipacion" className="mt-1 text-sm text-suave">
            Un cliente no puede reservar más cerca de la hora que esto. Tú sí puedes.
          </p>
        </div>
        <Mensaje error={error} />
        <Hecho aviso={aviso} />
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          Guardar ajustes
        </button>
      </form>
      <PaginaDeReservas slug={barberia.slug} />
    </section>
  );
}
