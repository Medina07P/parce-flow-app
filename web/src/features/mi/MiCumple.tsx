import { useState, type FormEvent } from 'react';
import { pedir } from '../../api/cliente';
import type { MiCumple as Datos } from '../../api/tipos';
import { useSesion } from '../../sesion/contexto';
import { CampoCumple, type Cumple } from '../fidelidad/CampoCumple';
import { cortesiaEnPalabras } from '../fidelidad/textos';
import { NO_SE_PUDO } from './CrearPerfil';
import { useMio } from './useMio';

/** El cumpleaños, solo si alguna de sus barberías lo celebra (spec 25). */
export function MiCumple() {
  const [datos] = useMio<Datos>('/mi/cumple');
  // Es opcional: si no carga, el resto del perfil sigue igual.
  if (datos.estado !== 'listo' || datos.datos.barberias.length === 0) return null;
  return <Formulario datos={datos.datos} />;
}

function Formulario({ datos }: { datos: Datos }) {
  const { auth } = useSesion();
  const [cumple, setCumple] = useState<Cumple | null>(datos.cumple ?? null);
  const [mensaje, setMensaje] = useState('');

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    setMensaje('');
    if (cumple && !(cumple.dia && cumple.mes)) {
      setMensaje('Elige el día y el mes, o deja los dos sin elegir.');
      return;
    }
    try {
      await pedir('/mi/cumple', await auth.token(), { metodo: 'PUT', cuerpo: { cumple } });
      setMensaje(cumple ? 'Cumpleaños guardado.' : 'Cumpleaños borrado de tu cuenta.');
    } catch {
      setMensaje(NO_SE_PUDO);
    }
  }

  return (
    <form onSubmit={(e) => void guardar(e)}>
      <fieldset className="min-w-0 space-y-3">
        <legend className="font-bold">Tu cumpleaños</legend>
        <ul className="text-sm break-words">
          {datos.barberias.map((b, i) => (
            <li key={i}>
              {b.nombre}: {cortesiaEnPalabras(b)}
            </li>
          ))}
        </ul>
        <p className="text-sm text-suave">
          Es opcional y sin el año. Anótalo al menos 7 días antes. Si una barbería ya tenía una
          fecha, vale la de ella y solo su equipo la corrige.
        </p>
        <CampoCumple valor={cumple} cambiar={setCumple} />
        <button type="submit" className="boton w-full">
          Guardar cumpleaños
        </button>
        <p role="status" className="empty:hidden">
          {mensaje}
        </p>
      </fieldset>
    </form>
  );
}
