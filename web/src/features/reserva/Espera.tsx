import { useCallback, useState, type ChangeEvent, type KeyboardEvent } from 'react';
import { Link } from 'react-router';
import { ErrorApi, pedir } from '../../api/cliente';
import { Mensaje } from '../../componentes/Mensaje';
import { Turnstile } from './Turnstile';

interface Props {
  ruta: string;
  barberia: string;
  pedido: { servicios: string[]; barbero: string | null; fecha: string };
  inicial: { nombre: string; celular: string };
  /** Se liberó mientras escribía. */
  hayCupo: () => void;
}

/** Va dentro del formulario de reserva: por eso no es otro `<form>`. */
export function Espera({ ruta, barberia, pedido, inicial, hayCupo }: Props) {
  const [abierta, setAbierta] = useState(false);
  const [datos, setDatos] = useState(inicial);
  const [autoriza, setAutoriza] = useState(false);
  const [comprobante, setComprobante] = useState('');
  const [intento, setIntento] = useState(0);
  const [enviando, setEnviando] = useState(false);
  const [error, setError] = useState<ErrorApi | null>(null);
  const [anotado, setAnotado] = useState(false);
  const alTener = useCallback((nuevo: string) => setComprobante(nuevo), []);

  async function anotarme() {
    if (enviando) return;
    if (!autoriza) return setError(new ErrorApi('dato_no_valido', 'autorizacion'));
    if (!comprobante) return setError(new ErrorApi('sin_verificar'));
    setError(null);
    setEnviando(true);
    try {
      await pedir(`${ruta}/espera`, null, {
        metodo: 'POST',
        cuerpo: { ...pedido, ...datos, autoriza, turnstile: comprobante },
      });
      setAnotado(true);
    } catch (fallo) {
      const problema = fallo instanceof ErrorApi ? fallo : new ErrorApi('sin_conexion');
      setComprobante('');
      setIntento((n) => n + 1);
      if (problema.codigo === 'hay_cupo') hayCupo();
      else setError(problema);
    } finally {
      setEnviando(false);
    }
  }

  if (anotado) {
    return (
      <p role="status" className="mt-3 rounded-2xl border-2 border-borde bg-superficie p-3">
        Listo. {barberia} te escribirá si se libera un cupo. No es una reserva ni está garantizado.
      </p>
    );
  }
  if (!abierta) {
    return (
      <button type="button" className="boton mt-3 w-full" onClick={() => setAbierta(true)}>
        Avísenme si se libera
      </button>
    );
  }
  const campo = (nombre: 'nombre' | 'celular') => ({
    className: 'campo mt-1 block',
    value: datos[nombre],
    // Enter no debe enviar la reserva de afuera.
    onKeyDown: (e: KeyboardEvent) => {
      if (e.key !== 'Enter') return;
      e.preventDefault();
      void anotarme();
    },
    onChange: (e: ChangeEvent<HTMLInputElement>) => {
      setDatos({ ...datos, [nombre]: e.target.value });
      setError(null);
    },
  });
  return (
    <div className="mt-3 space-y-3">
      <p className="text-sm text-suave">
        {barberia} te escribirá si se libera un cupo, sin garantía.
      </p>
      <label className="block font-bold">
        Nombre
        <input {...campo('nombre')} autoComplete="name" maxLength={80} />
      </label>
      <label className="block font-bold">
        Celular
        <input {...campo('celular')} type="tel" inputMode="tel" autoComplete="tel" />
      </label>
      <label className="flex min-h-11 cursor-pointer items-start gap-3">
        <input
          type="checkbox"
          className="mt-0.5 size-6 shrink-0 accent-acento"
          checked={autoriza}
          onChange={(e) => {
            setAutoriza(e.target.checked);
            setError(null);
          }}
        />
        <span>
          Autorizo a {barberia} a tratar mi nombre y celular para avisarme de un cupo, según la{' '}
          <Link to="/privacidad" target="_blank" className="font-bold text-acento underline">
            política de tratamiento
          </Link>
          .
        </span>
      </label>
      <Turnstile key={intento} alTener={alTener} />
      <Mensaje error={error} />
      <button
        type="button"
        className="boton-principal w-full"
        disabled={enviando}
        onClick={() => void anotarme()}
      >
        Anotarme
      </button>
    </div>
  );
}
