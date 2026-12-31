import { useEffect, useState } from 'react';
import { Link, Navigate, useLocation } from 'react-router';
import { Aviso, Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';
import { Formulario } from '../acceso/Formulario';
import { CrearPerfil } from './CrearPerfil';
import { guardarCita } from './guardarCita';
import { codigoDe } from './useMio';

const ERRORES: Record<string, string> = {
  cita_de_otra_cuenta: 'Esa cita ya está guardada en otra cuenta.',
  cita_no_encontrada: 'No encontramos esa cita.',
  demasiadas_peticiones: 'Demasiados intentos. Espera unos minutos.',
};

/** `/mi/guardar#codigo`: entra, crea el perfil si falta y guarda la cita. */
export function Guardar() {
  const codigo = useLocation().hash.slice(1);
  const { usuario } = useSesion();
  if (!/^[\w-]+$/.test(codigo)) return <Navigate to="/mi" replace />;
  if (usuario === undefined) return <Cargando />;
  if (!usuario) return <Formulario intro="Entra para guardar tu cita." />;
  return <Guardando key={codigo} codigo={codigo} />;
}

function Guardando({ codigo }: { codigo: string }) {
  const { auth } = useSesion();
  const [estado, setEstado] = useState('');
  const [intento, setIntento] = useState(0);

  useEffect(() => {
    let vigente = true;
    guardarCita(auth, codigo).then(
      () => vigente && setEstado('listo'),
      (error: unknown) => vigente && setEstado(codigoDe(error)),
    );
    return () => {
      vigente = false;
    };
  }, [auth, codigo, intento]);

  function reintentar() {
    setEstado('');
    setIntento((n) => n + 1);
  }

  if (estado === '') return <Cargando />;
  if (estado === 'listo') return <Navigate to="/mi" replace />;
  if (estado === 'no_encontrada') return <CrearPerfil creada={reintentar} />;
  return (
    <Aviso titulo="No se guardó la cita">
      <p>{ERRORES[estado] ?? 'Intenta de nuevo en un momento.'}</p>
      {!(estado in ERRORES) && (
        <button type="button" className="boton w-full" onClick={reintentar}>
          Reintentar
        </button>
      )}
      <Link className="boton w-full" to="/mi">
        Ir a mi perfil
      </Link>
    </Aviso>
  );
}
