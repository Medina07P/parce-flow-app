import { CirclePause, CirclePlay, Minus, Plus } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { Navigate, useNavigate, useParams } from 'react-router';
import type { PanelBarberia, Servicio } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Confirmar } from '../../componentes/Confirmar';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Interruptor } from '../../componentes/campos';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';

export function FormServicio() {
  return <ConBarberia>{(barberia) => <Cargar barberia={barberia} />}</ConBarberia>;
}

function Cargar({ barberia }: { barberia: PanelBarberia }) {
  const { sid } = useParams();
  if (barberia.rol !== 'dueno') return <Navigate to={`/b/${barberia.slug}/servicios`} replace />;
  return sid ? <Existente barberia={barberia} sid={sid} /> : <Formulario barberia={barberia} />;
}

function Existente({ barberia, sid }: { barberia: PanelBarberia; sid: string }) {
  const [lista, reintentar] = useRecurso<Servicio[]>(`/barberias/${barberia.id}/servicios`);
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  const servicio = lista.datos.find((s) => s.id === sid);
  if (!servicio) return <Navigate to={`/b/${barberia.slug}/servicios`} replace />;
  return <Formulario barberia={barberia} servicio={servicio} />;
}

const limitar = (minutos: number) => Math.min(480, Math.max(5, minutos));

function Formulario({ barberia, servicio }: { barberia: PanelBarberia; servicio?: Servicio }) {
  const ir = useNavigate();
  const { enviar, enviando, error } = useEnvio();
  const [nombre, setNombre] = useState(servicio?.nombre ?? '');
  const [duracion, setDuracion] = useState(servicio?.duracion_min ?? 30);
  const [precio, setPrecio] = useState(servicio ? String(servicio.precio) : '');
  const [visible, setVisible] = useState(servicio?.visible ?? true);
  const [confirmando, setConfirmando] = useState(false);
  const volver = `/b/${barberia.slug}/servicios`;
  const ruta = `/barberias/${barberia.id}/servicios`;

  async function mandar(cuerpo: object, aviso: string) {
    const guardado = await enviar<Servicio>(servicio ? `${ruta}/${servicio.id}` : ruta, {
      metodo: servicio ? 'PATCH' : 'POST',
      cuerpo,
    });
    if (guardado) void ir(volver, { state: { aviso } });
  }

  function guardar(evento: FormEvent) {
    evento.preventDefault();
    void mandar(
      {
        nombre,
        duracion_min: duracion,
        precio: Number(precio.replace(/\D/g, '')),
        visible,
        activo: servicio?.activo ?? true,
      },
      servicio ? 'Cambios guardados.' : 'Servicio creado.',
    );
  }

  /** Cambia solo si está activo; lo demás queda como estaba guardado. */
  function activar(activo: boolean) {
    setConfirmando(false);
    if (!servicio) return;
    const { nombre, duracion_min, precio, visible } = servicio;
    void mandar(
      { nombre, duracion_min, precio, visible, activo },
      activo ? 'Servicio activado.' : 'Servicio desactivado.',
    );
  }

  return (
    <section className="space-y-4">
      <Volver a={volver}>Servicios</Volver>
      <h1 className="text-3xl">{servicio ? servicio.nombre : 'Nuevo servicio'}</h1>
      <form className="space-y-4" onSubmit={guardar}>
        <label className="block font-bold">
          Nombre
          <input
            className="campo mt-1 aria-invalid:border-peligro"
            required
            maxLength={80}
            aria-invalid={error?.campo === 'nombre' || undefined}
            value={nombre}
            onChange={(e) => setNombre(e.target.value)}
          />
        </label>
        <div role="group" aria-label="Duración">
          <span className="font-bold">Duración</span>
          <div className="mt-1 flex items-center gap-2">
            <button
              type="button"
              className="boton w-12 px-0"
              aria-label="Cinco minutos menos"
              onClick={() => setDuracion((d) => limitar(d - 5))}
            >
              <Minus aria-hidden />
            </button>
            <output className="font-titulo flex-1 text-center text-xl font-extrabold tabular-nums">
              {duracion} min
            </output>
            <button
              type="button"
              className="boton w-12 px-0"
              aria-label="Cinco minutos más"
              onClick={() => setDuracion((d) => limitar(d + 5))}
            >
              <Plus aria-hidden />
            </button>
          </div>
        </div>
        <label className="block font-bold">
          Precio ({barberia.moneda})
          <input
            className="campo mt-1"
            required
            inputMode="numeric"
            pattern="[0-9. ]+"
            placeholder="0"
            value={precio}
            onChange={(e) => setPrecio(e.target.value)}
          />
        </label>
        <Interruptor
          titulo="Se ve al reservar"
          ayuda="Si lo apagas, solo tu equipo puede agendarlo."
          activo={visible}
          cambiar={setVisible}
        />
        <Mensaje error={error} />
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          {servicio ? 'Guardar cambios' : 'Crear servicio'}
        </button>
      </form>
      {servicio && (
        <div className="space-y-2 border-t-2 border-borde pt-4">
          {servicio.activo ? (
            <button
              type="button"
              className="boton boton-peligro w-full"
              disabled={enviando}
              onClick={() => setConfirmando(true)}
            >
              <CirclePause aria-hidden size={20} />
              Desactivar servicio
            </button>
          ) : (
            <button
              type="button"
              className="boton w-full"
              disabled={enviando}
              onClick={() => activar(true)}
            >
              <CirclePlay aria-hidden size={20} />
              Activar servicio
            </button>
          )}
          <p className="text-sm text-suave">
            No se borra. Deja de ofrecerse y lo puedes activar cuando quieras.
          </p>
        </div>
      )}
      {confirmando && (
        <Confirmar
          titulo="¿Desactivar el servicio?"
          detalle="Deja de ofrecerse. Lo puedes activar cuando quieras."
          si="Sí, desactivar"
          confirmar={() => activar(false)}
          volver={() => setConfirmando(false)}
        />
      )}
    </section>
  );
}
