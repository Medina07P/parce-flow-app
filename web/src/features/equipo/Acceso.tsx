import { KeyRound } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import type { Barbero } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Confirmar } from '../../componentes/Confirmar';
import { CopiarEnlace } from '../../componentes/CopiarEnlace';
import { Mensaje } from '../../componentes/Mensaje';
import { EstadoBarbero } from './Insignias';

interface Props {
  ruta: string;
  barbero: Barbero;
  cambiado: (barbero: Barbero) => void;
}

export function Acceso({ ruta, barbero, cambiado }: Props) {
  const { enviar, enviando, error } = useEnvio();
  const [correo, setCorreo] = useState('');
  const [confirmando, setConfirmando] = useState(false);
  const { acceso, nombre } = barbero;

  async function dar(evento: FormEvent) {
    evento.preventDefault();
    const guardado = await enviar<Barbero>(`${ruta}/acceso`, {
      metodo: 'PUT',
      cuerpo: { correo },
    });
    if (guardado) {
      setCorreo('');
      cambiado(guardado);
    }
  }

  async function quitar() {
    setConfirmando(false);
    const guardado = await enviar<Barbero>(`${ruta}/acceso`, { metodo: 'DELETE' });
    if (guardado) cambiado(guardado);
  }

  return (
    <section aria-label="Acceso" className="space-y-3 border-t-2 border-borde pt-5">
      <h2 className="text-xl">Acceso</h2>
      {!acceso ? (
        <form className="space-y-3" onSubmit={(e) => void dar(e)}>
          <p className="text-sm text-suave">
            Con acceso, {nombre} puede entrar a ver lo suyo. Sin acceso igual recibe reservas.
          </p>
          <label className="block font-bold">
            Correo de {nombre}
            <input
              className="campo mt-1"
              type="email"
              required
              value={correo}
              onChange={(e) => setCorreo(e.target.value)}
            />
          </label>
          <button type="submit" className="boton w-full" disabled={enviando}>
            <KeyRound aria-hidden size={18} />
            Dar acceso
          </button>
        </form>
      ) : acceso.es_dueno ? (
        <p>Entra con la cuenta de dueño ({acceso.correo}).</p>
      ) : (
        <>
          <p>
            <EstadoBarbero barbero={{ ...barbero, activo: true }} />
          </p>
          <p className="break-all">
            {acceso.correo}
            {!acceso.activo && <span className="text-suave"> aún no ha entrado.</span>}
          </p>
          {!acceso.activo && <CopiarEnlace texto="Copiar enlace" principal />}
          <button
            type="button"
            className="boton boton-peligro w-full"
            disabled={enviando}
            onClick={() => setConfirmando(true)}
          >
            Quitar acceso
          </button>
          <p className="text-sm text-suave">Quitar el acceso no borra su ficha ni sus citas.</p>
        </>
      )}
      <Mensaje error={error} />
      {confirmando && (
        <Confirmar
          titulo="¿Quitar el acceso?"
          detalle={`${nombre} ya no podrá entrar a esta barbería.`}
          si="Sí, quitar"
          confirmar={() => void quitar()}
          volver={() => setConfirmando(false)}
        />
      )}
    </section>
  );
}
