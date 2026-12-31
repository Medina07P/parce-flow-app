import { pedir } from '../../api/cliente';
import type { FidelidadCita } from '../../api/tipos';
import { useSesion } from '../../sesion/contexto';

/** ¿Esta cita completó la tarjeta? Sin conexión se responde que no. */
export function useGanoPremio(barberia: string) {
  const { auth } = useSesion();
  return async (cita: string) => {
    try {
      const f = await pedir<FidelidadCita>(
        `/barberias/${barberia}/citas/${cita}/fidelidad`,
        await auth.token(),
      );
      return f.ganado != null;
    } catch {
      return false;
    }
  };
}
