import { CircleCheck, Clock, Plus } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import type { DetalleBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Confirmar } from '../../componentes/Confirmar';
import { CopiarEnlace } from '../../componentes/CopiarEnlace';
import { Mensaje } from '../../componentes/Mensaje';

interface Props {
  barberia: DetalleBarberia;
  cambiada: (detalle: DetalleBarberia) => void;
}

export function Duenos({ barberia, cambiada }: Props) {
  const { enviar, enviando, error } = useEnvio();
  const [correo, setCorreo] = useState('');
  const [porQuitar, setPorQuitar] = useState<{ id: string; correo: string } | null>(null);
  const unico = barberia.duenos.length === 1;
  const ruta = `/admin/barberias/${barberia.id}/duenos`;

  async function agregar(evento: FormEvent) {
    evento.preventDefault();
    const detalle = await enviar<DetalleBarberia>(ruta, { metodo: 'POST', cuerpo: { correo } });
    if (detalle) {
      setCorreo('');
      cambiada(detalle);
    }
  }

  async function quitar(id: string) {
    setPorQuitar(null);
    const detalle = await enviar<DetalleBarberia>(`${ruta}/${id}`, { metodo: 'DELETE' });
    if (detalle) cambiada(detalle);
  }

  return (
    <section aria-label="Dueños" className="space-y-3 border-t-2 border-borde pt-5">
      <h2 className="text-xl">Dueños</h2>
      <ul>
        {barberia.duenos.map((d) => (
          <li
            key={d.id}
            className="flex items-center justify-between gap-2 border-t-2 border-borde py-2"
          >
            <div className="min-w-0 break-all">
              {d.correo}
              <br />
              <span
                className={`inline-flex items-center gap-1 rounded-full border-2 border-current px-2 text-sm font-bold ${d.activo ? 'text-bien' : 'insignia-aviso'}`}
              >
                {d.activo ? (
                  <CircleCheck aria-hidden size={14} />
                ) : (
                  <Clock aria-hidden size={14} />
                )}
                {d.activo ? 'Ya entró' : 'Invitación pendiente'}
              </span>
            </div>
            <button
              type="button"
              className="boton boton-peligro"
              aria-label={`Quitar ${d.correo}`}
              aria-describedby={unico ? 'unico-dueno' : undefined}
              disabled={unico || enviando}
              onClick={() => setPorQuitar(d)}
            >
              Quitar
            </button>
          </li>
        ))}
      </ul>
      {unico && (
        <p id="unico-dueno" className="text-suave">
          Es el único dueño. Para quitarlo, agrega otro primero.
        </p>
      )}
      <form className="space-y-3" onSubmit={(e) => void agregar(e)}>
        <label className="block font-bold">
          Correo del nuevo dueño
          <input
            className="campo mt-1"
            type="email"
            required
            value={correo}
            onChange={(e) => setCorreo(e.target.value)}
          />
        </label>
        <button type="submit" className="boton w-full" disabled={enviando}>
          <Plus aria-hidden size={18} />
          Agregar dueño
        </button>
      </form>
      <Mensaje error={error} />
      <CopiarEnlace texto="Copiar enlace de invitación" />
      <p className="text-suave">Envíaselo al dueño. Entra con ese mismo correo.</p>
      {porQuitar && (
        <Confirmar
          titulo="¿Quitar este dueño?"
          detalle={`${porQuitar.correo} ya no podrá entrar a esta barbería.`}
          si="Sí, quitar"
          confirmar={() => void quitar(porQuitar.id)}
          volver={() => setPorQuitar(null)}
        />
      )}
    </section>
  );
}
