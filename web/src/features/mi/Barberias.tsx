import { Heart } from 'lucide-react';
import { useState } from 'react';
import { Link } from 'react-router';
import { pedir } from '../../api/cliente';
import type { MiBarberia } from '../../api/tipos';
import { Estrella } from '../../componentes/Estrellas';
import { useSesion } from '../../sesion/contexto';
import { RecordarVolver } from '../cita/RecordarVolver';
import { MiTarjeta } from '../fidelidad/MiTarjeta';
import { fechaLarga } from '../reserva/textos';
import { NO_SE_PUDO } from './CrearPerfil';
import { useMio } from './useMio';

const promedio = new Intl.NumberFormat('es-CO', { maximumFractionDigits: 1 });

export function Barberias() {
  const { auth } = useSesion();
  const [lista, recargar] = useMio<MiBarberia[]>('/mi/barberias');
  const [mensaje, setMensaje] = useState('');

  async function marcar(b: MiBarberia) {
    setMensaje('');
    try {
      await pedir(`/mi/barberias/${b.id}/favorita`, await auth.token(), {
        metodo: b.favorita ? 'DELETE' : 'PUT',
      });
      recargar();
    } catch {
      setMensaje(NO_SE_PUDO);
    }
  }

  // Sin citas guardadas, el aviso de «Próximas» ya explica qué hacer.
  if (lista.estado === 'cargando' || (lista.estado === 'listo' && lista.datos.length === 0)) {
    return null;
  }
  return (
    <section className="space-y-3" aria-labelledby="barberias">
      <h2 id="barberias" className="text-2xl">
        Mis barberías
      </h2>
      <p role="alert" className="font-bold text-alerta empty:hidden">
        {mensaje}
      </p>
      {lista.estado === 'error' ? (
        <button type="button" className="boton w-full" onClick={recargar}>
          Reintentar
        </button>
      ) : (
        <ul className="space-y-3">
          {lista.datos.map((b) => (
            <li key={b.id} className="tarjeta space-y-2 p-4">
              <div className="flex items-start justify-between gap-2">
                <h3 className="min-w-0 text-xl font-bold break-words">{b.nombre}</h3>
                <button
                  type="button"
                  className="-mt-2 -mr-2 grid size-11 shrink-0 cursor-pointer place-items-center rounded-full"
                  aria-label={`Favorita: ${b.nombre}`}
                  aria-pressed={b.favorita}
                  onClick={() => void marcar(b)}
                >
                  <Heart
                    aria-hidden
                    size={22}
                    className={b.favorita ? 'fill-acento text-acento' : 'text-suave'}
                  />
                </button>
              </div>
              <p>
                {b.visitas === 0
                  ? 'Aún sin visitas'
                  : `${b.visitas} ${b.visitas === 1 ? 'visita' : 'visitas'}`}
                {b.ultima_visita && ` · última el ${fechaLarga(b.ultima_visita).toLowerCase()}`}
              </p>
              {b.fidelidad && <MiTarjeta avance={b.fidelidad} />}
              {typeof b.promedio === 'number' && (
                <p className="flex items-center gap-1 text-sm text-suave">
                  <Estrella llena tamano={16} />
                  {promedio.format(b.promedio)} que le diste
                </p>
              )}
              <RecordarVolver codigo={b.codigo} />
              <Link
                className="boton"
                to={`/b/${b.slug}${b.servicios?.length ? `?servicios=${b.servicios.join(',')}` : ''}`}
              >
                Reservar de nuevo
              </Link>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
