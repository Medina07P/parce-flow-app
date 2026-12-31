import { useState, type FormEvent } from 'react';
import { Navigate, useNavigate } from 'react-router';
import type { Barbero, PanelBarberia, Permiso } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Opcion } from '../../componentes/campos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { fechaDeHoy } from './textos';

export function FormPermiso() {
  return <ConBarberia>{(barberia) => <Traer barberia={barberia} />}</ConBarberia>;
}

function Traer({ barberia }: { barberia: PanelBarberia }) {
  const [lista, reintentar] = useRecurso<Barbero[]>(`/barberias/${barberia.id}/barberos`);
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  const mio = lista.datos.find((b) => b.es_mio);
  if (barberia.rol === 'barbero' && !mio) {
    return <Navigate to={`/b/${barberia.slug}/panel`} replace />;
  }
  return <Nuevo barberia={barberia} barberos={lista.datos} mio={mio?.id} />;
}

function Campo({
  titulo,
  ...props
}: { titulo: string } & React.InputHTMLAttributes<HTMLInputElement>) {
  return (
    <label className="block font-bold">
      {titulo}
      <input {...props} required className="campo mt-1" />
    </label>
  );
}

function Nuevo({
  barberia: { id, slug, rol },
  barberos,
  mio,
}: {
  barberia: PanelBarberia;
  barberos: Barbero[];
  mio?: string;
}) {
  const navegar = useNavigate();
  const { enviar, enviando, error } = useEnvio();
  const dueno = rol === 'dueno';
  const hoy = fechaDeHoy();
  const [quien, setQuien] = useState<string | null>(dueno ? null : (mio ?? null));
  const [porHoras, setPorHoras] = useState(false);
  const [desde, setDesde] = useState(hoy);
  const [hasta, setHasta] = useState(hoy);
  const [de, setDe] = useState('14:00');
  const [a, setA] = useState('16:00');
  const [motivo, setMotivo] = useState('');
  const lista = `/b/${slug}/permisos`;
  const titulo = dueno ? 'Registrar permiso' : 'Pedir permiso';
  // Quien pide, pide para adelante; el dueño puede anotar algo que ya pasó.
  const minimo = dueno ? undefined : hoy;

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    const cuerpo = {
      barbero_id: quien,
      desde,
      hasta: porHoras ? desde : hasta,
      ...(porHoras ? { hora_desde: de, hora_hasta: a } : {}),
      motivo,
    };
    const creado = await enviar<Permiso>(`/barberias/${id}/permisos`, { metodo: 'POST', cuerpo });
    if (!creado) return;
    // Lo del dueño queda aprobado: se revisa qué citas quedaron dentro.
    if (dueno) navegar(`${lista}/${creado.id}/citas`, { state: { aviso: 'Permiso registrado.' } });
    else navegar(lista, { state: { aviso: 'Solicitud enviada.' } });
  }

  return (
    <form className="space-y-4" onSubmit={guardar}>
      <Volver a={lista}>{dueno ? 'Permisos' : 'Mis permisos'}</Volver>
      <h1 className="text-3xl">{titulo}</h1>
      {dueno && (
        <fieldset>
          <legend className="font-bold">¿Para quién?</legend>
          <div className="mt-2 flex flex-wrap gap-2">
            <Opcion type="radio" name="quien" checked={!quien} onChange={() => setQuien(null)}>
              Toda la barbería
            </Opcion>
            {barberos
              .filter((b) => b.activo)
              .map((b) => (
                <Opcion
                  key={b.id}
                  type="radio"
                  name="quien"
                  checked={quien === b.id}
                  onChange={() => setQuien(b.id)}
                >
                  {b.nombre}
                </Opcion>
              ))}
          </div>
        </fieldset>
      )}
      <fieldset>
        <legend className="font-bold">¿Cuánto tiempo?</legend>
        <div className="mt-2 flex flex-wrap gap-2">
          <Opcion type="radio" name="tipo" checked={!porHoras} onChange={() => setPorHoras(false)}>
            Días completos
          </Opcion>
          <Opcion type="radio" name="tipo" checked={porHoras} onChange={() => setPorHoras(true)}>
            Unas horas
          </Opcion>
        </div>
      </fieldset>
      {porHoras ? (
        <>
          <Campo
            titulo="Día"
            type="date"
            min={minimo}
            value={desde}
            onChange={(e) => setDesde(e.target.value)}
          />
          <div className="grid grid-cols-2 gap-2">
            <Campo titulo="De" type="time" value={de} onChange={(e) => setDe(e.target.value)} />
            <Campo titulo="A" type="time" value={a} onChange={(e) => setA(e.target.value)} />
          </div>
        </>
      ) : (
        <div className="grid grid-cols-2 gap-2">
          <Campo
            titulo="Desde"
            type="date"
            min={minimo}
            value={desde}
            onChange={(e) => {
              setDesde(e.target.value);
              if (hasta < e.target.value) setHasta(e.target.value);
            }}
          />
          <Campo
            titulo="Hasta"
            type="date"
            min={desde}
            value={hasta}
            onChange={(e) => setHasta(e.target.value)}
          />
        </div>
      )}
      <label className="block font-bold">
        Motivo (opcional)
        <textarea
          className="campo mt-1 py-2"
          rows={2}
          maxLength={200}
          value={motivo}
          onChange={(e) => setMotivo(e.target.value)}
        />
        <span className="block text-sm font-normal text-suave">
          No escribas datos de salud. Con «asunto personal» basta.
        </span>
      </label>
      <Mensaje error={error} />
      <button type="submit" className="boton-principal w-full" disabled={enviando}>
        {dueno ? titulo : 'Enviar solicitud'}
      </button>
      <p className="text-sm text-suave">
        {dueno
          ? 'Lo que registras tú queda aprobado de una vez.'
          : 'Mientras no la aprueben, sigues recibiendo reservas.'}
      </p>
    </form>
  );
}
