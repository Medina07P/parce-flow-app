import { X } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { useEnvio } from '../../api/useEnvio';
import { Mensaje } from '../../componentes/Mensaje';

const SUGERIDOS = [
  { nombre: 'Corte', duracion_min: 30 },
  { nombre: 'Barba', duracion_min: 20 },
  { nombre: 'Corte y barba', duracion_min: 45 },
];

/** Los servicios de casi toda barbería: el dueño solo pone el precio (spec 20 §11). */
export function Sugeridos({ barberia, creados }: { barberia: string; creados: () => void }) {
  const { enviar, enviando, error } = useEnvio();
  const [quitados, setQuitados] = useState<string[]>([]);
  const [precios, setPrecios] = useState<Record<string, string>>({});
  const quedan = SUGERIDOS.filter((s) => !quitados.includes(s.nombre));
  if (!quedan.length) return null;

  async function crear(evento: FormEvent) {
    evento.preventDefault();
    let alguno = false;
    for (const s of quedan) {
      const nuevo = await enviar(`/barberias/${barberia}/servicios`, {
        metodo: 'POST',
        cuerpo: {
          ...s,
          precio: Number((precios[s.nombre] ?? '').replace(/\D/g, '')),
          visible: true,
          activo: true,
        },
      });
      if (nuevo === null) break;
      alguno = true;
    }
    // Lo que alcanzó a crearse ya se ve.
    if (alguno) creados();
  }

  return (
    <form className="tarjeta space-y-3 p-4" onSubmit={(e) => void crear(e)}>
      <p className="font-bold">Empieza con estos y pon tus precios</p>
      {quedan.map((s) => (
        <div key={s.nombre} className="flex items-end gap-2">
          <label className="min-w-0 flex-1 font-bold">
            {s.nombre} <span className="font-normal text-suave">{s.duracion_min} min</span>
            <input
              className="campo mt-1"
              aria-label={`Precio de ${s.nombre}`}
              required
              inputMode="numeric"
              pattern="[0-9. ]+"
              placeholder="Precio"
              value={precios[s.nombre] ?? ''}
              onChange={(e) => setPrecios((p) => ({ ...p, [s.nombre]: e.target.value }))}
            />
          </label>
          <button
            type="button"
            className="boton w-12 px-0"
            aria-label={`Quitar ${s.nombre}`}
            onClick={() => setQuitados((q) => [...q, s.nombre])}
          >
            <X aria-hidden size={18} />
          </button>
        </div>
      ))}
      <Mensaje error={error} />
      <button type="submit" className="boton-principal w-full" disabled={enviando}>
        Crear estos servicios
      </button>
    </form>
  );
}
