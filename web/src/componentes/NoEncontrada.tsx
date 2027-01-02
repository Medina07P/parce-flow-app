import { Link } from 'react-router';
import { Aviso } from './Estados';

/** La dirección se conserva para que se vea qué se abrió (spec 26). */
export function NoEncontrada() {
  return (
    <Aviso titulo="No encontramos esta página">
      {/* React lo sube al `<head>` y lo quita al salir. */}
      <meta name="robots" content="noindex" />
      <Link to="/" className="boton-principal w-full">
        Ir al inicio
      </Link>
    </Aviso>
  );
}
