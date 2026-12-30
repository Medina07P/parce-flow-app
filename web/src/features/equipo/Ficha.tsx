import { CalendarDays, Camera, CirclePause, CirclePlay } from 'lucide-react';
import { useCallback, useState, type FormEvent } from 'react';
import { Navigate, useParams } from 'react-router';
import type { Barbero, PanelBarberia, Servicio } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Confirmar } from '../../componentes/Confirmar';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { Tostada } from '../../componentes/Tostada';
import { Volver } from '../../componentes/Volver';
import { resumenSemana } from '../horario/horas';
import { ConBarberia } from '../panel/ConBarberia';
import { Acceso } from './Acceso';
import { Avatar } from './Avatar';
import { CamposBarbero, type DatosBarbero } from './CamposBarbero';
import { PermisosBarbero } from './PermisosBarbero';
import { useEquipo } from './useEquipo';

export function Ficha() {
  return <ConBarberia>{(barberia) => <Traer barberia={barberia} />}</ConBarberia>;
}

function Traer({ barberia }: { barberia: PanelBarberia }) {
  const { bid } = useParams();
  const { datos, error, reintentar } = useEquipo(barberia.id);
  if (barberia.rol !== 'dueno') return <Navigate to={`/b/${barberia.slug}/panel`} replace />;
  if (error) return <AvisoError codigo={error} reintentar={reintentar} />;
  if (!datos) return <Cargando />;
  const barbero = datos.barberos.find((b) => b.id === bid);
  if (!barbero) return <Navigate to={`/b/${barberia.slug}/barberos`} replace />;
  return (
    <Editar key={barbero.id} barberia={barberia} inicial={barbero} servicios={datos.servicios} />
  );
}

function Editar({
  barberia,
  inicial,
  servicios,
}: {
  barberia: PanelBarberia;
  inicial: Barbero;
  servicios: Servicio[];
}) {
  const { enviar, enviando, error } = useEnvio();
  const [barbero, setBarbero] = useState(inicial);
  const [datos, setDatos] = useState<DatosBarbero>({
    nombre: inicial.nombre,
    color: inicial.color,
    servicios: inicial.servicios,
  });
  const [aviso, setAviso] = useState('');
  const quitarAviso = useCallback(() => setAviso(''), []);
  const [confirmando, setConfirmando] = useState(false);
  const ruta = `/barberias/${barberia.id}/barberos/${barbero.id}`;

  async function mandar(cuerpo: DatosBarbero & { activo: boolean }, mensaje: string) {
    setAviso('');
    const guardado = await enviar<Barbero>(ruta, { metodo: 'PATCH', cuerpo });
    if (guardado) {
      setBarbero(guardado);
      setAviso(mensaje);
    }
  }

  function guardar(evento: FormEvent) {
    evento.preventDefault();
    void mandar({ ...datos, activo: barbero.activo }, 'Cambios guardados.');
  }

  /** Cambia solo si está activo; lo demás queda como estaba guardado. */
  function activar(activo: boolean) {
    setConfirmando(false);
    const { nombre, color, servicios } = barbero;
    void mandar(
      { nombre, color, servicios, activo },
      activo ? 'Barbero activado.' : 'Barbero desactivado.',
    );
  }

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/barberos`}>Barberos</Volver>
      <div className="flex items-center gap-4 rounded-2xl border-2 border-texto bg-superficie p-4">
        <Avatar barbero={barbero} />
        <div className="min-w-0">
          <h1 className="text-2xl break-words">{barbero.nombre}</h1>
          <p className="text-suave">{barbero.activo ? 'Barbero' : 'Desactivado'}</p>
        </div>
      </div>
      <form className="space-y-4" onSubmit={guardar}>
        <CamposBarbero
          datos={datos}
          servicios={servicios}
          nombreMalo={error?.campo === 'nombre'}
          cambiar={setDatos}
        />
        <Mensaje error={error} />
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          Guardar cambios
        </button>
      </form>
      <ul className="border-t-2 border-borde [&>li:last-child]:border-b-0">
        <Renglon
          a={`/b/${barberia.slug}/barberos/${barbero.id}/horario`}
          inicio={<CalendarDays aria-hidden className="shrink-0" />}
        >
          <Titulo>Horario</Titulo>
          <span className="text-sm text-suave">
            {resumenSemana(barbero.horario) || 'Sin horario no recibe reservas'}
          </span>
        </Renglon>
        <Renglon
          a={`/b/${barberia.slug}/barberos/${barbero.id}/perfil`}
          inicio={<Camera aria-hidden className="shrink-0" />}
        >
          <Titulo>Perfil</Titulo>
          <span className="text-sm text-suave">Foto, especialidades y redes</span>
        </Renglon>
      </ul>
      <Acceso ruta={ruta} barbero={barbero} cambiado={setBarbero} />
      {barbero.acceso && !barbero.acceso.es_dueno && <PermisosBarbero ruta={ruta} />}
      <div className="space-y-2 border-t-2 border-borde pt-4">
        {barbero.activo ? (
          <button
            type="button"
            className="boton boton-peligro w-full"
            disabled={enviando}
            onClick={() => setConfirmando(true)}
          >
            <CirclePause aria-hidden size={20} />
            Desactivar barbero
          </button>
        ) : (
          <button
            type="button"
            className="boton w-full"
            disabled={enviando}
            onClick={() => activar(true)}
          >
            <CirclePlay aria-hidden size={20} />
            Activar barbero
          </button>
        )}
        <p className="text-sm text-suave">
          No se borra. Deja de recibir reservas; el acceso se quita aparte.
        </p>
      </div>
      {confirmando && (
        <Confirmar
          titulo="¿Desactivar el barbero?"
          detalle="Deja de recibir reservas. Lo puedes activar cuando quieras."
          si="Sí, desactivar"
          confirmar={() => activar(false)}
          volver={() => setConfirmando(false)}
        />
      )}
      <Tostada aviso={aviso} quitar={quitarAviso} />
    </section>
  );
}
