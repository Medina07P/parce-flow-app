import { Check } from 'lucide-react';
import type { Servicio } from '../../api/tipos';
import { Opcion } from '../../componentes/campos';
import { COLORES } from './colores';

export interface DatosBarbero {
  nombre: string;
  color: number;
  servicios: string[];
}

interface Props {
  datos: DatosBarbero;
  servicios: Servicio[];
  nombreMalo: boolean;
  cambiar: (datos: DatosBarbero) => void;
}

/** Nombre, color y servicios: lo mismo al crear que al editar. */
export function CamposBarbero({ datos, servicios, nombreMalo, cambiar }: Props) {
  // Los desactivados solo se muestran si ya los tenía, para no perderlos sin querer.
  const ofrecidos = servicios.filter((s) => s.activo || datos.servicios.includes(s.id));
  const marcar = (id: string, marcado: boolean) =>
    cambiar({
      ...datos,
      servicios: marcado ? [...datos.servicios, id] : datos.servicios.filter((s) => s !== id),
    });
  return (
    <>
      <label className="block font-bold">
        Nombre
        <input
          className="campo mt-1 aria-invalid:border-peligro"
          required
          maxLength={80}
          aria-invalid={nombreMalo || undefined}
          value={datos.nombre}
          onChange={(e) => cambiar({ ...datos, nombre: e.target.value })}
        />
      </label>
      <fieldset>
        <legend className="font-bold">Color en la agenda</legend>
        <div className="mt-1 grid grid-cols-[repeat(auto-fill,minmax(2.75rem,1fr))] gap-1">
          {COLORES.map(([nombre, fondo], i) => (
            <label
              key={fondo}
              className="relative grid h-11 cursor-pointer place-items-center rounded-xl text-[#16213a] has-checked:outline-3 has-checked:-outline-offset-3 has-checked:outline-texto has-focus-visible:outline-3 has-focus-visible:outline-acento"
              style={{ background: fondo }}
            >
              <input
                type="radio"
                name="color"
                aria-label={nombre}
                className="peer absolute opacity-0"
                checked={datos.color === i}
                onChange={() => cambiar({ ...datos, color: i })}
              />
              <Check aria-hidden size={20} className="hidden peer-checked:block" />
            </label>
          ))}
        </div>
      </fieldset>
      <fieldset>
        <legend className="font-bold">Servicios que hace</legend>
        {ofrecidos.length === 0 && <p className="text-suave">Primero agrega tus servicios.</p>}
        <div className="mt-1 flex flex-wrap gap-2">
          {ofrecidos.map((s) => (
            <Opcion
              key={s.id}
              type="checkbox"
              checked={datos.servicios.includes(s.id)}
              onChange={(e) => marcar(s.id, e.target.checked)}
            >
              {s.nombre}
            </Opcion>
          ))}
        </div>
      </fieldset>
    </>
  );
}
