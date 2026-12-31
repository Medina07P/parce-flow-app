import { MailCheck } from 'lucide-react';
import { useState } from 'react';
import { Navigate } from 'react-router';
import { Aviso, Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';
import { Formulario } from './Formulario';
import { mensajeDe } from './mensajes';

export function Entrar() {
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

  return <Formulario intro="¡Quiubo! Entra a ver tu barbería." />;
}
