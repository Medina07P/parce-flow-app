import { useState, type FormEvent } from 'react';
import { ErrorApi, pedir } from '../../api/cliente';
import type { EnlaceDeCita } from '../../api/tipos';
import { Estrella } from '../../componentes/Estrellas';
import { Mensaje } from '../../componentes/Mensaje';

const PALABRAS = ['Mala', 'Regular', 'Buena', 'Muy buena', 'Excelente'];
const MAXIMO = 280;

/** El formulario «¿Cómo te fue?» de una cita atendida. */
export function Calificar({
  codigo,
  barbero,
  hecha,
  cambio,
}: {
  codigo: string;
  barbero: string;
  hecha: (cita: EnlaceDeCita) => void;
  /** La cita ya no admite calificación: hay que volver a leerla. */
  cambio: () => void;
}) {
  const [estrellas, setEstrellas] = useState(0);
  const [comentario, setComentario] = useState('');
  const [enviando, setEnviando] = useState(false);
  const [error, setError] = useState<ErrorApi | null>(null);

  async function publicar(evento: FormEvent) {
    evento.preventDefault();
    setEnviando(true);
    setError(null);
    try {
      hecha(
        await pedir<EnlaceDeCita>('/publico/cita/calificacion', null, {
          metodo: 'POST',
          cabeceras: { 'X-Codigo-Cita': codigo },
          cuerpo: { estrellas, comentario },
        }),
      );
    } catch (fallo) {
      if (!(fallo instanceof ErrorApi)) throw fallo;
      if (fallo.codigo === 'cita_no_calificable' || fallo.codigo === 'plazo_vencido') cambio();
      else setError(fallo);
      setEnviando(false);
    }
  }

  return (
    <form onSubmit={(e) => void publicar(e)} className="space-y-3">
      <fieldset className="text-center">
        <legend className="mx-auto font-bold">Tu calificación</legend>
        <div className="flex justify-center">
          {PALABRAS.map((_, i) => (
            <label
              key={i}
              className="relative grid size-12 cursor-pointer place-items-center rounded-xl has-focus-visible:outline-3 has-focus-visible:outline-acento"
            >
              <input
                type="radio"
                name="estrellas"
                className="absolute opacity-0"
                aria-label={`${i + 1} de 5`}
                checked={estrellas === i + 1}
                onChange={() => setEstrellas(i + 1)}
              />
              <Estrella llena={i < estrellas} tamano={34} />
            </label>
          ))}
        </div>
        <p aria-live="polite" className="text-sm text-suave">
          {PALABRAS[estrellas - 1] ?? 'Toca una estrella'}
        </p>
      </fieldset>
      <label className="block space-y-1 font-bold">
        Comentario (opcional)
        <textarea
          className="campo font-normal"
          rows={3}
          maxLength={MAXIMO}
          value={comentario}
          onChange={(e) => setComentario(e.target.value)}
        />
      </label>
      <p className="text-right text-sm text-suave">
        {comentario.length} de {MAXIMO}
      </p>
      <p className="text-sm text-suave">
        Tu primer nombre y tu comentario se verán en la página de {barbero}.
      </p>
      <Mensaje error={error} />
      <button type="submit" className="boton-principal w-full" disabled={!estrellas || enviando}>
        Publicar calificación
      </button>
    </form>
  );
}
