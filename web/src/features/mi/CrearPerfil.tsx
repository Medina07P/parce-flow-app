import { useState, type FormEvent } from 'react';
import { Link } from 'react-router';
import { pedir } from '../../api/cliente';
import { useSesion } from '../../sesion/contexto';
import { codigoDe } from './useMio';

export const ERRORES_CUENTA: Record<string, string> = {
  dato_no_valido: 'Revisa el nombre y el celular.',
  demasiadas_peticiones: 'Demasiados intentos. Espera unos minutos.',
  sin_conexion: 'Sin conexión. Vuelve a intentarlo.',
};
export const NO_SE_PUDO = 'No se pudo guardar. Intenta de nuevo en un momento.';

/** La primera vez: el nombre y la aceptación de la política. */
export function CrearPerfil({ creada }: { creada: () => void }) {
  const { auth } = useSesion();
  const [nombre, setNombre] = useState('');
  const [celular, setCelular] = useState('');
  const [acepta, setAcepta] = useState(false);
  const [mensaje, setMensaje] = useState('');
  const [ocupado, setOcupado] = useState(false);

  async function enviar(evento: FormEvent) {
    evento.preventDefault();
    setOcupado(true);
    setMensaje('');
    try {
      await pedir('/mi/cuenta', await auth.token(), {
        metodo: 'PUT',
        cuerpo: { nombre, celular, acepta },
      });
      creada();
    } catch (error) {
      setMensaje(ERRORES_CUENTA[codigoDe(error)] ?? NO_SE_PUDO);
      setOcupado(false);
    }
  }

  return (
    <form className="space-y-3" onSubmit={(e) => void enviar(e)}>
      <h1 className="text-3xl">Crea tu perfil</h1>
      <p className="text-suave">Para guardar tus citas y ver tu historial.</p>
      <label className="block space-y-1 font-bold">
        <span>Nombre</span>
        <input
          className="campo"
          autoComplete="name"
          required
          maxLength={80}
          value={nombre}
          onChange={(e) => setNombre(e.target.value)}
        />
      </label>
      <label className="block space-y-1 font-bold">
        <span>Celular (opcional)</span>
        <input
          className="campo"
          type="tel"
          autoComplete="tel"
          value={celular}
          onChange={(e) => setCelular(e.target.value)}
        />
      </label>
      <label className="flex min-h-11 items-center gap-3">
        <input
          type="checkbox"
          className="size-5 shrink-0"
          required
          checked={acepta}
          onChange={(e) => setAcepta(e.target.checked)}
        />
        <span>Acepto el tratamiento de mis datos.</span>
      </label>
      <Link to="/privacidad" className="flex min-h-11 items-center text-sm text-acento underline">
        Leer la política de datos
      </Link>
      <p role="alert" className="font-bold text-alerta empty:hidden">
        {mensaje}
      </p>
      <button type="submit" className="boton-principal w-full" disabled={ocupado}>
        Crear mi perfil
      </button>
      <button type="button" className="boton w-full" onClick={() => void auth.salir()}>
        Usar otro correo
      </button>
    </form>
  );
}
