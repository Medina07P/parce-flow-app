import { useState, type FormEvent } from 'react';
import { Link } from 'react-router';
import { useSesion } from '../../sesion/contexto';
import { CampoClave } from './CampoClave';
import { IconoGoogle } from './IconoGoogle';
import { mensajeDe } from './mensajes';

type Modo = 'entrar' | 'crear' | 'recuperar';

const TITULOS: Record<Modo, string> = {
  entrar: 'Entrar',
  crear: 'Crear cuenta',
  recuperar: 'Recuperar contraseña',
};

/** Google, correo, crear la cuenta y recuperar la contraseña. */
export function Formulario({ intro }: { intro: string }) {
  const { auth } = useSesion();
  const [modo, setModo] = useState<Modo>('entrar');
  const [correo, setCorreo] = useState('');
  const [clave, setClave] = useState('');
  const [confirmacion, setConfirmacion] = useState('');
  const [mensaje, setMensaje] = useState('');
  const [ocupado, setOcupado] = useState(false);

  async function intentar(accion: () => Promise<void>, exito = '') {
    setOcupado(true);
    setMensaje('');
    try {
      await accion();
      setMensaje(exito);
    } catch (error) {
      setMensaje(mensajeDe(error));
    } finally {
      setOcupado(false);
    }
  }

  function enviar(evento: FormEvent) {
    evento.preventDefault();
    if (modo === 'recuperar') {
      void intentar(
        () => auth.recuperarClave(correo),
        'Si el correo tiene cuenta, te llegará un enlace.',
      );
    } else if (modo === 'crear' && clave !== confirmacion) {
      setMensaje('Las contraseñas no coinciden.');
    } else if (modo === 'crear') {
      void intentar(() => auth.crearCuenta(correo, clave));
    } else {
      void intentar(() => auth.entrarConCorreo(correo, clave));
    }
  }

  return (
    <section className="space-y-4">
      <h1 className="text-3xl">{TITULOS[modo]}</h1>
      {modo === 'entrar' && <p className="text-suave">{intro}</p>}
      {modo !== 'recuperar' && (
        <button
          type="button"
          className="boton w-full"
          disabled={ocupado}
          onClick={() => void intentar(() => auth.entrarConGoogle())}
        >
          <IconoGoogle />
          Continuar con Google
        </button>
      )}
      <form className="space-y-3" onSubmit={enviar}>
        <label className="block space-y-1 font-bold">
          <span>Correo</span>
          <input
            className="campo"
            type="email"
            autoComplete="email"
            required
            value={correo}
            onChange={(e) => setCorreo(e.target.value)}
          />
        </label>
        {modo !== 'recuperar' && (
          <CampoClave
            key={modo}
            etiqueta="Contraseña"
            autoComplete={modo === 'crear' ? 'new-password' : 'current-password'}
            valor={clave}
            alCambiar={setClave}
          />
        )}
        {modo === 'crear' && (
          <CampoClave
            etiqueta="Confirmar contraseña"
            autoComplete="new-password"
            valor={confirmacion}
            alCambiar={setConfirmacion}
          />
        )}
        <button type="submit" className="boton-principal w-full" disabled={ocupado}>
          {modo === 'recuperar' ? 'Enviar enlace' : TITULOS[modo]}
        </button>
      </form>
      <p role="alert">{mensaje}</p>
      <div className="flex flex-wrap gap-2">
        {(Object.keys(TITULOS) as Modo[])
          .filter((otro) => otro !== modo)
          .map((otro) => (
            <button
              key={otro}
              type="button"
              className="min-h-11 text-acento underline"
              onClick={() => {
                setModo(otro);
                setMensaje('');
                setConfirmacion('');
              }}
            >
              {otro === 'entrar' ? 'Ya tengo cuenta' : TITULOS[otro]}
            </button>
          ))}
      </div>
      <p className="flex flex-wrap gap-4 text-sm">
        <Link to="/terminos" className="min-h-11 py-3 text-suave underline">
          Términos del servicio
        </Link>
        <Link to="/privacidad" className="min-h-11 py-3 text-suave underline">
          Política de datos
        </Link>
      </p>
    </section>
  );
}
