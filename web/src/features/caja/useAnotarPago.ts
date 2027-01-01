import { claveNueva } from '../../api/clave';
import type { CitaAgenda, Medio } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { encolar, esLocal, leerCola, type CitaVista } from '../../sinConexion/cola';
import { MEDIOS } from './medios';

/** Anota el medio de pago; sin señal, o detrás de algo por subir, va a la cola. */
export function useAnotarPago(barberia: string) {
  const { enviar, enviando, error, olvidar } = useEnvio();

  async function anotar(cita: CitaAgenda, medio: Medio): Promise<string | null> {
    const hecho = `Pago en ${MEDIOS.find(([m]) => m === medio)![1]} anotado.`;
    const aLaCola = () => {
      const vista: CitaVista = { ...cita };
      delete vista.por_subir;
      encolar({ tipo: 'pago', clave: claveNueva(), barberia, cita: vista, medio });
      return hecho;
    };
    const detras =
      esLocal(cita.id) ||
      leerCola().some((p) => !p.rechazo && p.barberia === barberia && p.cita.id === cita.id);
    if (detras) return aLaCola();
    let codigo = '';
    const quedo = await enviar<CitaAgenda>(
      `/barberias/${barberia}/citas/${cita.id}/pago`,
      { metodo: 'PUT', cuerpo: { medio }, espera: 15000 },
      (fallo) => (codigo = fallo.codigo),
    );
    if (quedo) return hecho;
    if (codigo !== 'sin_conexion') return null;
    olvidar();
    return aLaCola();
  }

  return { anotar, enviando, error, olvidar };
}
