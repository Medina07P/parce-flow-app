import { useState, type FormEvent } from 'react';
import { Navigate, useNavigate, useSearchParams } from 'react-router';
import type { Barbero, PanelBarberia, Servicio } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { CamposBarbero, type DatosBarbero } from './CamposBarbero';

export function NuevoBarbero() {
  return <ConBarberia>{(barberia) => <Traer barberia={barberia} />}</ConBarberia>;
}

function Traer({ barberia }: { barberia: PanelBarberia }) {
  const [servicios, reintentar] = useRecurso<Servicio[]>(`/barberias/${barberia.id}/servicios`);
  if (barberia.rol !== 'dueno') return <Navigate to={`/b/${barberia.slug}/panel`} replace />;
  if (servicios.estado === 'cargando') return <Cargando />;
  if (servicios.estado === 'error') {
    return <AvisoError codigo={servicios.codigo} reintentar={reintentar} />;
  }
  return <Formulario barberia={barberia} servicios={servicios.datos} />;
}

function Formulario({
  barberia,
  servicios,
}: {
  barberia: PanelBarberia;
  servicios: Servicio[];
}) {
  const ir = useNavigate();
  const [parametros] = useSearchParams();
  const soyYo = parametros.has('yo');
  const { enviar, enviando, error } = useEnvio();
  const [datos, setDatos] = useState<DatosBarbero>({ nombre: '', color: 0, servicios: [] });
  const volver = `/b/${barberia.slug}/barberos`;

  async function crear(evento: FormEvent) {
    evento.preventDefault();
    const creado = await enviar<Barbero>(`/barberias/${barberia.id}/barberos`, {
      metodo: 'POST',
      cuerpo: { ...datos, activo: true, soy_yo: soyYo },
    });
    if (creado) void ir(volver, { state: { aviso: 'Barbero creado.' } });
  }

  return (
    <section className="space-y-4">
      <Volver a={volver}>Barberos</Volver>
      <h1 className="text-3xl">{soyYo ? 'Tu ficha de barbero' : 'Nuevo barbero'}</h1>
      {soyYo && <p className="text-suave">Queda ligada a tu cuenta, no necesitas otra.</p>}
      <form className="space-y-4" onSubmit={(e) => void crear(e)}>
        <CamposBarbero
          datos={datos}
          servicios={servicios}
          nombreMalo={error?.campo === 'nombre'}
          cambiar={setDatos}
        />
        <Mensaje error={error} />
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          {soyYo ? 'Crear mi ficha' : 'Crear barbero'}
        </button>
      </form>
    </section>
  );
}
