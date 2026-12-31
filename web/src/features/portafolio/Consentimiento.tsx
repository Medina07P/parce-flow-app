import { CircleAlert } from 'lucide-react';
import { useState, type FormEvent } from 'react';

/** Se pregunta antes de la primera publicación de cada persona. */
export function Consentimiento({ aceptar }: { aceptar: () => void }) {
  const [marcado, setMarcado] = useState(false);
  const [falta, setFalta] = useState(false);

  function seguir(evento: FormEvent) {
    evento.preventDefault();
    if (marcado) aceptar();
    else setFalta(true);
  }

  return (
    <form className="space-y-4" onSubmit={seguir} noValidate>
      <h1 className="text-3xl">Antes de publicar</h1>
      <p>Lo que subas lo puede ver cualquiera que abra tu página.</p>
      <label className="flex min-h-11 cursor-pointer items-start gap-3">
        <input
          type="checkbox"
          className="accent-acento mt-0.5 size-6 shrink-0"
          checked={marcado}
          onChange={(e) => setMarcado(e.target.checked)}
        />
        <span>Confirmo que tengo permiso de las personas que aparecen en lo que publique.</span>
      </label>
      {falta && !marcado && (
        <p role="alert" className="text-peligro flex gap-2 font-medium">
          <CircleAlert aria-hidden size={18} className="mt-1 shrink-0" />
          Marca la casilla para poder publicar.
        </p>
      )}
      <button type="submit" className="boton-principal w-full">
        Continuar
      </button>
      <p className="text-suave text-sm">Solo se pregunta la primera vez.</p>
    </form>
  );
}
