import { useState } from 'react';
import { Link } from 'react-router';
import { pedir } from '../../api/cliente';
import type { MiCita, MisCitas } from '../../api/tipos';
import { Confirmar } from '../../componentes/Confirmar';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Estrellas } from '../../componentes/Estrellas';
import { useSesion } from '../../sesion/contexto';
import { hora12 } from '../horario/horas';
import { fechaLarga, pesos } from '../reserva/textos';
import { NO_SE_PUDO } from './CrearPerfil';
import { useMio } from './useMio';
import { Barberias } from './Barberias';

function estadoDe(c: MiCita) {
  if (c.estado === 'cancelada') return 'Cancelada';
  if (c.estado === 'completada') return 'Atendida';
  if (c.estado === 'no_asistio') return 'No asististe';
  if (c.pasada) return 'Ya pasó';
  return c.estado === 'reservada' ? 'Pendiente' : 'Confirmada';
}

function Tarjeta({ cita, quitar }: { cita: MiCita; quitar: () => void }) {
  return (
    <li className="tarjeta space-y-2 p-4">
      <h3 className="text-xl font-bold">{cita.barberia}</h3>
      <p>
        {fechaLarga(cita.fecha)}, {hora12(cita.hora)}
      </p>
      <p>
        {cita.servicio} con {cita.barbero}
      </p>
      <p className="text-sm text-suave">
        {pesos(cita.precio, cita.moneda)} · {estadoDe(cita)}
      </p>
      {cita.calificacion && <Estrellas valor={cita.calificacion.estrellas} />}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <Link className="boton" to={`/c#${cita.codigo}`}>
          {cita.calificable === 'disponible' ? 'Calificar' : 'Ver cita'}
        </Link>
        <button type="button" className="min-h-11 cursor-pointer text-suave underline" onClick={quitar}>
          Quitar del perfil
        </button>
      </div>
    </li>
  );
}

function Seccion({
  id,
  titulo,
  citas,
  vacio,
  quitar,
}: {
  id: string;
  titulo: string;
  citas: MiCita[];
  vacio: string;
  quitar: (cita: MiCita) => void;
}) {
  return (
    <section className="space-y-3" aria-labelledby={id}>
      <h2 id={id} className="text-2xl">
        {titulo}
      </h2>
      {citas.length === 0 ? (
        <p className="text-suave">{vacio}</p>
      ) : (
        <ul className="space-y-3">
          {citas.map((c) => (
            <Tarjeta key={c.cita} cita={c} quitar={() => quitar(c)} />
          ))}
        </ul>
      )}
    </section>
  );
}

export function Citas() {
  const { auth } = useSesion();
  const [mias, recargar] = useMio<MisCitas>('/mi/citas?pagina=0');
  /** Las páginas pedidas con «Ver más». */
  const [mas, setMas] = useState<MisCitas[]>([]);
  const [porQuitar, setPorQuitar] = useState<MiCita | null>(null);
  const [mensaje, setMensaje] = useState('');
  /** Al quitar una cita cambian las visitas por barbería. */
  const [cambios, setCambios] = useState(0);

  if (mias.estado === 'cargando') return <Cargando />;
  if (mias.estado === 'error') return <AvisoError codigo={mias.codigo} reintentar={recargar} />;

  const paginas = [mias.datos, ...mas];
  const historial = paginas.flatMap((p) => p.historial);
  const hayMas = paginas[paginas.length - 1].hay_mas;

  async function verMas() {
    setMensaje('');
    try {
      const pagina = await pedir<MisCitas>(`/mi/citas?pagina=${paginas.length}`, await auth.token());
      setMas((antes) => [...antes, pagina]);
    } catch {
      setMensaje('No se pudo traer más. Intenta de nuevo.');
    }
  }

  async function quitar(cita: MiCita) {
    setPorQuitar(null);
    setMensaje('');
    try {
      await pedir(`/mi/citas/${cita.cita}`, await auth.token(), { metodo: 'DELETE' });
      setMas([]);
      setCambios((n) => n + 1);
      recargar();
    } catch {
      setMensaje(NO_SE_PUDO);
    }
  }

  return (
    <div className="space-y-6">
      <p role="alert" className="font-bold text-alerta empty:hidden">
        {mensaje}
      </p>
      <Seccion
        id="proximas"
        titulo="Próximas"
        citas={mias.datos.proximas}
        vacio={
          historial.length === 0
            ? 'Todavía no tienes citas guardadas. Al reservar, o desde el enlace de una cita, guárdala aquí.'
            : 'No tienes citas por venir.'
        }
        quitar={setPorQuitar}
      />
      <Barberias key={cambios} />
      <Seccion
        id="historial"
        titulo="Historial"
        citas={historial}
        vacio="Aquí quedan las que ya pasaron."
        quitar={setPorQuitar}
      />
      {hayMas && (
        <button type="button" className="boton w-full" onClick={() => void verMas()}>
          Ver más
        </button>
      )}
      {porQuitar && (
        <Confirmar
          titulo="¿Quitar esta cita de tu perfil?"
          detalle="La cita no se cancela: solo deja de aparecer aquí."
          si="Sí, quitarla"
          confirmar={() => void quitar(porQuitar)}
          volver={() => setPorQuitar(null)}
        />
      )}
    </div>
  );
}
