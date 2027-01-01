import { MailCheck } from 'lucide-react';
import { useState } from 'react';
import { Aviso } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';
import { mensajeDe } from './mensajes';

/** Con sesión pero sin correo verificado, no se sigue. */
export function Verificar() {
  const { auth, usuario } = useSesion();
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

  if (!usuario) return null;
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
