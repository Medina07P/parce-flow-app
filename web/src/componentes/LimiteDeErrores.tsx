import { Component, type ReactNode } from 'react';
import { Link, useLocation } from 'react-router';
import { anotarError } from '../errores/registrar';
import { Aviso } from './Estados';
import { Logo } from './Logo';

/** Reemplaza toda la pantalla: no usa la sesión ni ningún otro estado que pueda estar roto. */
function AlgoFallo() {
  return (
    <div className="mx-auto max-w-md">
      <header className="p-4">
        <Logo />
      </header>
      <main className="px-4 pb-8">
        <Aviso titulo="Algo falló">
          <button
            type="button"
            className="boton-principal w-full"
            onClick={() => window.location.reload()}
          >
            Recargar
          </button>
          <Link to="/" className="boton w-full">
            Ir al inicio
          </Link>
        </Aviso>
      </main>
    </div>
  );
}

class Limite extends Component<{ visita: string; children: ReactNode }, { fallo: boolean }> {
  state = { fallo: false };

  static getDerivedStateFromError() {
    return { fallo: true };
  }

  componentDidCatch(error: unknown) {
    anotarError(error);
  }

  componentDidUpdate(antes: { visita: string }, estadoAntes: { fallo: boolean }) {
    // Solo si ya estaba a la vista: si la pantalla nueva es la que falla, no se reintenta.
    if (estadoAntes.fallo && antes.visita !== this.props.visita) this.setState({ fallo: false });
  }

  render() {
    return this.state.fallo ? <AlgoFallo /> : this.props.children;
  }
}

export function LimiteDeErrores({ children }: { children: ReactNode }) {
  // `key` cambia en cada navegación, aun a la misma dirección: así «Ir al inicio» reintenta.
  return <Limite visita={useLocation().key}>{children}</Limite>;
}
