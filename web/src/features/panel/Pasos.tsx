import { Check, ChevronRight } from 'lucide-react';
import { Link } from 'react-router';
import { Titulo } from '../../componentes/Renglon';

export const cuantos = (n: number, uno: string) => `${n} ${uno}${n === 1 ? '' : 's'}`;

/** Lo que falta para que los clientes puedan reservar. */
export function Pasos({
  slug,
  conServicio,
  conBarbero,
  faltan,
  sinServicios,
}: {
  slug: string;
  conServicio: number;
  conBarbero: number;
  faltan: string[];
  sinServicios: string[];
}) {
  const soloHorarios = conServicio > 0 && conBarbero > 0 && faltan.length > 0;
  return (
    <>
      <div>
        <h2 className="text-xl">
          {soloHorarios
            ? 'Falta un paso'
            : conServicio && conBarbero
              ? 'Falta un paso'
              : conServicio
              ? 'Vas bien. Sigue el equipo.'
              : 'Deja tu barbería lista'}
        </h2>
        <p className="text-suave">
          {soloHorarios
            ? 'Con los horarios, tus clientes ya podrán reservar.'
            : 'Con esto tus clientes podrán reservar.'}
        </p>
      </div>
      <ol className="tarjeta px-4">
        <Paso
          numero={1}
          a={`/b/${slug}/servicios`}
          hecho={conServicio > 0}
          titulo={conServicio ? 'Servicios' : 'Agrega tus servicios'}
          detalle={
            conServicio
              ? `Hecho: ${cuantos(conServicio, 'servicio')}`
              : 'Qué haces, cuánto dura y cuánto vale'
          }
        />
        <Paso
          numero={2}
          a={`/b/${slug}/barberos`}
          hecho={conBarbero > 0}
          titulo={conBarbero ? 'Barberos' : 'Agrega tus barberos'}
          detalle={
            conBarbero ? `Hecho: ${cuantos(conBarbero, 'barbero')}` : 'Incluido tú, si cortas'
          }
        />
        <Paso
          numero={3}
          a={conBarbero ? `/b/${slug}/barberos` : undefined}
          hecho={conBarbero > 0 && faltan.length === 0}
          titulo="Pon los horarios"
          detalle={detalleHorarios(conBarbero, faltan)}
        />
        {conServicio > 0 && sinServicios.length > 0 && (
          <Paso
            numero={4}
            a={`/b/${slug}/barberos`}
            titulo="Marca los servicios de cada barbero"
            detalle={`Falta marcar los servicios de ${new Intl.ListFormat('es').format(sinServicios)}`}
          />
        )}
      </ol>
    </>
  );
}

function detalleHorarios(barberos: number, faltan: string[]) {
  if (!barberos) return 'Cuando tengas barberos';
  if (!faltan.length) return 'Hecho';
  const lista = new Intl.ListFormat('es').format(faltan);
  return `${faltan.length === 1 ? 'Falta' : 'Faltan'} ${lista}`;
}

/** El primer uso es una secuencia, por eso se numera. Sin `a`, todavía no se puede hacer. */
function Paso({
  numero,
  titulo,
  detalle,
  hecho = false,
  a,
}: {
  numero: number;
  titulo: string;
  detalle: string;
  hecho?: boolean;
  a?: string;
}) {
  const marco = hecho
    ? 'border-bien text-bien'
    : a
      ? 'border-texto'
      : 'border-dashed border-borde text-suave';
  const contenido = (
    <>
      <span
        aria-hidden="true"
        className={`font-titulo grid size-10 shrink-0 place-items-center rounded-xl border-2 text-lg font-extrabold ${marco}`}
      >
        {hecho ? <Check size={22} /> : numero}
      </span>
      <span className="min-w-0 flex-1">
        <Titulo>{titulo}</Titulo>
        <span className="text-sm text-suave">{detalle}</span>
      </span>
      {a && <ChevronRight aria-hidden className="shrink-0" />}
    </>
  );
  const clase = 'flex min-h-18 items-center gap-3 py-2';
  return (
    <li className="border-b border-borde last:border-b-0">
      {a ? (
        <Link to={a} className={clase}>
          {contenido}
        </Link>
      ) : (
        <div className={clase}>{contenido}</div>
      )}
    </li>
  );
}
