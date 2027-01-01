import { Bookmark, BookmarkCheck } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Link } from 'react-router';
import { useSesion } from '../../sesion/contexto';
import { guardarCita } from './guardarCita';

/** Al reservar con sesión se guarda sola; si no se puede, o sin sesión, queda el enlace. */
export function BotonGuardar({ codigo, alReservar }: { codigo: string; alReservar?: boolean }) {
  const { auth, usuario } = useSesion();
  const [guardada, setGuardada] = useState(false);
  const sola = alReservar && Boolean(usuario);

  useEffect(() => {
    if (!sola) return;
    let vigente = true;
    guardarCita(auth, codigo).then(
      () => vigente && setGuardada(true),
      () => {},
    );
    return () => {
      vigente = false;
    };
  }, [auth, codigo, sola]);

  if (guardada) {
    return (
      <Link className="boton w-full" to="/mi">
        <BookmarkCheck aria-hidden size={18} />
        Guardada en tu perfil
      </Link>
    );
  }
  return (
    <Link className="boton w-full" to={`/mi/guardar#${codigo}`}>
      <Bookmark aria-hidden size={18} />
      Guardar en mi perfil
    </Link>
  );
}
