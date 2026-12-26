import { Monitor, Moon, Sun } from 'lucide-react';
import { useEffect, useState } from 'react';
import { aplicarTema, guardarTema, leerTema, type Tema } from './tema';

const OPCIONES = [
  { tema: 'claro', nombre: 'Claro', Icono: Sun },
  { tema: 'oscuro', nombre: 'Oscuro', Icono: Moon },
  { tema: 'sistema', nombre: 'Sistema', Icono: Monitor },
] as const;

export function ControlTema() {
  const [elegido, setElegido] = useState<Tema>(leerTema);

  useEffect(() => {
    aplicarTema(elegido);
    const consulta = window.matchMedia?.('(prefers-color-scheme: dark)');
    const seguir = () => aplicarTema(elegido);
    consulta?.addEventListener('change', seguir);
    return () => consulta?.removeEventListener('change', seguir);
  }, [elegido]);

  return (
    <div role="group" aria-label="Tema" className="flex gap-1">
      {OPCIONES.map(({ tema, nombre, Icono }) => (
        <button
          key={tema}
          type="button"
          aria-label={nombre}
          aria-pressed={elegido === tema}
          className="boton min-w-11 px-0 aria-pressed:border-acento aria-pressed:text-acento"
          onClick={() => {
            guardarTema(tema);
            setElegido(tema);
          }}
        >
          <Icono aria-hidden size={18} />
        </button>
      ))}
    </div>
  );
}
