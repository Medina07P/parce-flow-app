import { useState, type FormEvent } from 'react';
import { Link, Navigate } from 'react-router';
import type { AjustesCajaDatos, Barbero, PanelBarberia, Servicio } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Interruptor, Opcion } from '../../componentes/campos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';

export function AjustesCaja() {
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
  const [caja, reintentar] = useRecurso<AjustesCajaDatos>(`${base}/caja`);
  const [barberos, otraVez] = useRecurso<Barbero[]>(`${base}/barberos`);
  const [servicios, repetir] = useRecurso<Servicio[]>(`${base}/servicios`);
  if (caja.estado === 'error') {
    return <AvisoError codigo={caja.codigo} reintentar={reintentar} />;
  }
  if (barberos.estado === 'error') {
    return <AvisoError codigo={barberos.codigo} reintentar={otraVez} />;
  }
  if (servicios.estado === 'error') {
    return <AvisoError codigo={servicios.codigo} reintentar={repetir} />;
  }
  if (
    caja.estado === 'cargando' ||
    barberos.estado === 'cargando' ||
    servicios.estado === 'cargando'
  ) {
    return <Cargando />;
  }
  return (
    <Formulario
      barberia={barberia}
      inicial={caja.datos}
      barberos={barberos.datos.filter((b) => b.activo)}
      servicios={servicios.datos.filter((s) => s.activo)}
    />
  );
}

const clave = (barbero: string, servicio: string | null) => `${barbero}:${servicio ?? ''}`;

const leer = (a: AjustesCajaDatos): Record<string, string> =>
  Object.fromEntries(
    a.porcentajes.map((p) => [clave(p.barbero_id, p.servicio_id ?? null), String(p.porcentaje)]),
  );

function Formulario({
  barberia,
  inicial,
  barberos,
  servicios,
}: {
  barberia: PanelBarberia;
  inicial: AjustesCajaDatos;
  barberos: Barbero[];
  servicios: Servicio[];
}) {
  const { enviar, enviando, error } = useEnvio();
  const [guardado, setGuardado] = useState(inicial);
  const [activa, setActiva] = useState(inicial.activa);
  const [base, setBase] = useState(inicial.base);
  const [valores, setValores] = useState(() => leer(inicial));
  const [recalcular, setRecalcular] = useState(false);
  const [aviso, setAviso] = useState('');

  const porcentajes = Object.entries(valores)
    .filter(([, v]) => v !== '')
    .map(([k, v]) => {
      const [barbero_id, servicio] = k.split(':');
      return { barbero_id, servicio_id: servicio || null, porcentaje: Number(v) };
    });
  const antes = leer(guardado);
  const cambiaron =
    base !== guardado.base ||
    [...new Set([...Object.keys(antes), ...Object.keys(valores)])].some(
      (k) => (antes[k] ?? '') !== (valores[k] ?? ''),
    );
  // Encendida por primera vez no hay nada que recalcular.
  const ofrecer = guardado.activa && cambiaron;

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    setAviso('');
    const quedo = await enviar<AjustesCajaDatos>(`/barberias/${barberia.id}/caja`, {
      metodo: 'PUT',
      cuerpo: { activa, base, porcentajes, recalcular: ofrecer && recalcular },
    });
    if (quedo) {
      setGuardado(quedo);
      setRecalcular(false);
      setAviso('Caja guardada.');
    }
  }

  const campo = (nombre: string, k: string, sugerido?: string) => (
    <label key={k} className="flex items-center justify-between gap-3">
      <span className="min-w-0 font-bold break-words">{nombre}</span>
      <span className="flex shrink-0 items-center gap-2">
        <input
          aria-label={`Porcentaje de ${nombre}`}
          className="campo w-24 text-right"
          type="number"
          inputMode="numeric"
          min={1}
          max={100}
          placeholder={sugerido}
          value={valores[k] ?? ''}
          onChange={(e) => {
            setAviso('');
            setValores((v) => ({ ...v, [k]: e.target.value }));
          }}
        />
        %
      </span>
    </label>
  );

  return (
    <section className="space-y-4">
      {guardado.activa ? (
        <Volver a={`/b/${barberia.slug}/caja`}>Caja</Volver>
      ) : (
        <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      )}
      <h1 className="text-3xl">Ajustes de caja</h1>
      <form className="space-y-4" onSubmit={(e) => void guardar(e)}>
        <Interruptor
          titulo="Usar la caja"
          ayuda="Anota cómo te pagan y calcula cuánto le toca a cada barbero."
          activo={activa}
          cambiar={(si) => {
            setAviso('');
            setActiva(si);
          }}
        />
        {activa && (
          <>
            <fieldset className="space-y-2">
              <legend className="font-bold">Cuánto gana cada barbero</legend>
              <p className="text-sm text-suave">
                Porcentaje de cada servicio. Déjalo vacío si no gana comisión.
              </p>
              {barberos.map((b) => campo(b.nombre, clave(b.id, null)))}
            </fieldset>
            <details className="tarjeta px-4 py-1">
              <summary className="cursor-pointer py-3 font-bold">Más opciones</summary>
              <div className="space-y-4 pt-1 pb-3">
                <fieldset>
                  <legend className="font-bold">En servicios gratis o con descuento</legend>
                  <div className="mt-1 flex flex-wrap gap-2">
                    <Opcion
                      type="radio"
                      name="base"
                      checked={base === 'completo'}
                      onChange={() => setBase('completo')}
                    >
                      Sobre el precio completo
                    </Opcion>
                    <Opcion
                      type="radio"
                      name="base"
                      checked={base === 'cobrado'}
                      onChange={() => setBase('cobrado')}
                    >
                      Sobre lo cobrado
                    </Opcion>
                  </div>
                </fieldset>
                {barberos.map((b) => (
                  <fieldset key={b.id} className="space-y-2">
                    <legend className="font-bold">{b.nombre}, por servicio</legend>
                    {servicios
                      .filter((s) => b.servicios.includes(s.id))
                      .map((s) =>
                        campo(s.nombre, clave(b.id, s.id), valores[clave(b.id, null)] || undefined),
                      )}
                  </fieldset>
                ))}
              </div>
            </details>
          </>
        )}
        {ofrecer && (
          <label className="flex min-h-11 cursor-pointer items-center gap-3">
            <input
              type="checkbox"
              className="size-5"
              checked={recalcular}
              onChange={(e) => setRecalcular(e.target.checked)}
            />
            Aplicar también a lo que no se ha pagado
          </label>
        )}
        <Mensaje error={error} />
        <Hecho aviso={aviso} />
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          Guardar
        </button>
        {guardado.activa && (
          <Link to={`/b/${barberia.slug}/caja`} className="boton w-full">
            Ver la caja
          </Link>
        )}
      </form>
    </section>
  );
}
