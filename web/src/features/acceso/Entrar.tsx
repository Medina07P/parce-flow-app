import { MailCheck } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { Link, Navigate } from 'react-router';
import { Aviso, Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';
import { CampoClave } from './CampoClave';
import { IconoGoogle } from './IconoGoogle';

type Modo = 'entrar' | 'crear' | 'recuperar';

const TITULOS: Record<Modo, string> = {
  entrar: 'Entrar',
  crear: 'Crear cuenta',
  recuperar: 'Recuperar contraseña',
};

const ERRORES: Record<string, string> = {
  'auth/invalid-credential': 'Correo o contraseña incorrectos.',
  'auth/email-already-in-use': 'Ese correo ya tiene cuenta. Entra o recupera la contraseña.',
  'auth/weak-password': 'La contraseña debe tener al menos 6 caracteres.',
  'auth/invalid-email': 'Ese correo no es válido.',
  'auth/too-many-requests': 'Demasiados intentos. Espera un momento.',
  'auth/network-request-failed': 'Sin conexión. Vuelve a intentarlo.',
};

function mensajeDe(error: unknown): string {
  const codigo = (error as { code?: string }).code ?? '';
  return ERRORES[codigo] ?? 'No se pudo completar. Intenta de nuevo.';
}

export function Entrar() {
  const { auth, usuario } = useSesion();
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

  if (usuario === undefined) return <Cargando />;
  if (usuario?.verificado) return <Navigate to="/" replace />;
  if (usuario) {
    return (
      <Aviso titulo="Verifica tu correo">
        <p className="flex gap-2">
          <MailCheck aria-hidden size={20} />
          Te enviamos un enlace a {usuario.correo}.
        </p>
        <div className="flex flex-wrap gap-2">
          <button
            type="button"
            className="boton-principal"
            disabled={ocupado}
            onClick={() =>
              void intentar(() => auth.actualizar(), 'Todavía no aparece verificado.')
            }
          >
            Ya lo verifiqué
          </button>
          <button
            type="button"
            className="boton"
            disabled={ocupado}
            onClick={() => void intentar(() => auth.reenviarVerificacion(), 'Enlace enviado.')}
          >
            Reenviar
          </button>
          <button type="button" className="boton" onClick={() => void auth.salir()}>
            Usar otro correo
          </button>
        </div>
        <p role="alert" className="font-medium">
          {mensaje}
        </p>
      </Aviso>
    );
  }

  return (
    <section className="space-y-4">
      <h1 className="text-3xl">{TITULOS[modo]}</h1>
      {modo === 'entrar' && <p className="text-suave">¡Quiubo! Entra a ver tu barbería.</p>}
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
