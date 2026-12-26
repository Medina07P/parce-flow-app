import { CircleAlert } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { Navigate, useNavigate, useParams } from 'react-router';
import type { Barbero, Jornada, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Interruptor, Opcion } from '../../componentes/campos';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { DIAS } from './horas';

export function Dia() {
  return <ConBarberia>{(barberia) => <Traer barberia={barberia} />}</ConBarberia>;
}

function Traer({ barberia: { id, slug, rol } }: { barberia: PanelBarberia }) {
  const { bid, dia: texto } = useParams();
  const [lista, reintentar] = useRecurso<Barbero[]>(`/barberias/${id}/barberos`);
  if (rol !== 'dueno') return <Navigate to={`/b/${slug}/horario`} replace />;
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  const barbero = lista.datos.find((b) => b.id === bid);
  const dia = Number(texto);
  if (!barbero || !DIAS[dia]) return <Navigate to={`/b/${slug}/barberos`} replace />;
  return (
    <Editar
      key={`${barbero.id}-${dia}`}
      ruta={`/barberias/${id}/barberos/${barbero.id}/horario`}
      volver={`/b/${slug}/barberos/${barbero.id}/horario`}
      semana={barbero.horario}
      dia={dia}
    />
  );
}

/** Qué está mal en lo escrito. El servidor lo vuelve a comprobar. */
function revisar(j: Jornada) {
  if (j.salida <= j.entrada) return 'La salida debe ser después de la entrada.';
  const { descanso_desde: desde, descanso_hasta: hasta } = j;
  if (desde && hasta && !(j.entrada < desde && desde < hasta && hasta < j.salida)) {
    return 'El descanso debe quedar dentro del turno.';
  }
  return '';
}

function Hora({
  titulo,
  valor,
  malo,
  cambiar,
}: {
  titulo: string;
  valor: string;
  malo: boolean;
  cambiar: (valor: string) => void;
}) {
  return (
    <label className="block font-bold">
      {titulo}
      <input
        type="time"
        required
        className="campo mt-1"
        value={valor}
        aria-invalid={malo || undefined}
        onChange={(e) => cambiar(e.target.value)}
      />
    </label>
  );
}

function Editar({
  ruta,
  volver,
  semana,
  dia,
}: {
  ruta: string;
  volver: string;
  semana: Jornada[];
  dia: number;
}) {
  const navegar = useNavigate();
  const { enviar, enviando, error } = useEnvio();
  const actual = semana.find((j) => j.dia === dia);
  const [trabaja, setTrabaja] = useState(Boolean(actual));
  const [entrada, setEntrada] = useState(actual?.entrada ?? '09:00');
  const [salida, setSalida] = useState(actual?.salida ?? '19:00');
  const [descansa, setDescansa] = useState(Boolean(actual?.descanso_desde));
  const [desde, setDesde] = useState(actual?.descanso_desde ?? '13:00');
  const [hasta, setHasta] = useState(actual?.descanso_hasta ?? '14:00');
  const [otros, setOtros] = useState<number[]>([]);
  const [problema, setProblema] = useState('');

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    const nueva: Jornada = {
      dia,
      entrada,
      salida,
      ...(descansa ? { descanso_desde: desde, descanso_hasta: hasta } : {}),
    };
    const mal = trabaja ? revisar(nueva) : '';
    setProblema(mal);
    if (mal) return;
    const cambiados = [dia, ...otros];
    const jornadas = semana
      .filter((j) => !cambiados.includes(j.dia))
      .concat(trabaja ? cambiados.map((d) => ({ ...nueva, dia: d })) : [])
      .sort((a, b) => a.dia - b.dia);
    if (await enviar<Barbero>(ruta, { metodo: 'PUT', cuerpo: { jornadas } })) {
      navegar(volver, { state: { aviso: 'Horario guardado.' } });
    }
  }

  const malo = Boolean(problema);
  return (
    <form className="space-y-4" onSubmit={guardar} noValidate>
      <Volver a={volver}>Horario</Volver>
      <h1 className="text-3xl">{DIAS[dia]}</h1>
      <Interruptor
        titulo="Trabaja este día"
        ayuda="Si lo apagas, ese día no recibe reservas."
        activo={trabaja}
        cambiar={setTrabaja}
      />
      {trabaja && (
        <>
          <div className="grid grid-cols-2 gap-2">
            <Hora titulo="Entrada" valor={entrada} malo={malo} cambiar={setEntrada} />
            <Hora titulo="Salida" valor={salida} malo={malo} cambiar={setSalida} />
          </div>
          {problema && (
            <p role="alert" className="flex gap-2 font-medium text-peligro">
              <CircleAlert aria-hidden size={18} className="mt-1 shrink-0" />
              {problema}
            </p>
          )}
          <Interruptor
            titulo="Tiene descanso"
            ayuda="Para el almuerzo, por ejemplo."
            activo={descansa}
            cambiar={setDescansa}
          />
          {descansa && (
            <div className="grid grid-cols-2 gap-2">
              <Hora titulo="Desde" valor={desde} malo={malo} cambiar={setDesde} />
              <Hora titulo="Hasta" valor={hasta} malo={malo} cambiar={setHasta} />
            </div>
          )}
        </>
      )}
      <fieldset>
        <legend className="font-bold">Usar este mismo horario también</legend>
        <div className="mt-2 flex flex-wrap gap-2">
          {DIAS.map(
            (nombre, d) =>
              d !== dia && (
                <Opcion
                  key={nombre}
                  type="checkbox"
                  checked={otros.includes(d)}
                  onChange={(e) =>
                    setOtros(e.target.checked ? [...otros, d] : otros.filter((x) => x !== d))
                  }
                >
                  {nombre}
                </Opcion>
              ),
          )}
        </div>
      </fieldset>
      <Mensaje error={error} />
      <button type="submit" className="boton-principal w-full" disabled={enviando}>
        Guardar día
      </button>
    </form>
  );
}
