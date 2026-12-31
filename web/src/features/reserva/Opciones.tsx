import { ChevronRight, Star, Users } from 'lucide-react';
import type { BarberoOfrecido, ServicioOfrecido } from '../../api/tipos';
import { nota } from '../../componentes/nota';
import { Paso, Tarjeta } from './Paso';
import { Retrato } from './Retrato';
import { pesos } from './textos';

export const CUALQUIERA = 'cualquiera';

export function PasoServicio({
  servicios,
  moneda,
  elegido,
  elegir,
}: {
  servicios: ServicioOfrecido[];
  moneda: string;
  elegido: string | null;
  elegir: (id: string) => void;
}) {
  return (
    <Paso numero={1} titulo="Servicio">
      <div className="space-y-2">
        {servicios.map((s) => (
          <Tarjeta
            key={s.id}
            name="servicio"
            checked={elegido === s.id}
            onChange={() => elegir(s.id)}
            titulo={s.nombre}
            detalle={`${s.duracion_min} min · ${pesos(s.precio, moneda)}`}
          />
        ))}
      </div>
    </Paso>
  );
}

export function PasoBarbero({
  slug,
  barberos,
  elegido,
  elegir,
  numero = 2,
  sinNadie = 'Por ahora nadie ofrece este servicio. Elige otro.',
}: {
  numero?: number;
  /** Qué hacer si nadie lo ofrece. */
  sinNadie?: string;
  slug: string;
  /** Solo quienes hacen el servicio elegido. */
  barberos: BarberoOfrecido[];
  elegido: string | null;
  elegir: (id: string) => void;
}) {
  const opcion = (id: string) => ({
    name: 'barbero',
    checked: elegido === id,
    onChange: () => elegir(id),
  });
  return (
    <Paso numero={numero} titulo="Barbero">
      {barberos.length === 0 ? (
        <p>{sinNadie}</p>
      ) : (
        <div className="space-y-2">
          <Tarjeta
            {...opcion(CUALQUIERA)}
            inicio={
              <span
                aria-hidden="true"
                className="grid size-12 shrink-0 place-items-center rounded-2xl bg-texto text-fondo"
              >
                <Users size={24} />
              </span>
            }
            titulo="Cualquiera"
            detalle="El que esté libre a esa hora"
          />
          {barberos.map((b) => (
            <div key={b.id}>
              <Tarjeta
                {...opcion(b.id)}
                inicio={<Retrato barbero={b} />}
                titulo={b.nombre}
                detalle={
                  (b.descripcion || b.calificaciones > 0) && (
                    <>
                      {b.descripcion}
                      {b.promedio != null && (
                        <span className="flex items-center gap-1 font-bold text-texto">
                          <Star aria-hidden size={14} className="fill-acento text-acento" />
                          {nota(b.promedio)} ({b.calificaciones})
                        </span>
                      )}
                    </>
                  )
                }
              />
              {/* En otra pestaña, para no perder lo ya elegido. */}
              <a
                className="inline-flex min-h-11 items-center gap-1 text-sm font-bold text-acento"
                href={`/b/${slug}/con/${b.identificador}`}
                target="_blank"
                rel="noopener"
              >
                Ver trabajos de {b.nombre}
                <ChevronRight aria-hidden size={16} />
              </a>
            </div>
          ))}
        </div>
      )}
    </Paso>
  );
}
