import type { Jornada } from '../../api/tipos';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { DIAS, hora12, turno } from './horas';

// La misma escala para todos los días, de 6 a. m. a 10 p. m., para compararlos de un vistazo.
const INICIO = 6 * 60;
const FIN = 22 * 60;

const minutos = (texto: string) => {
  const [h, m] = texto.split(':').map(Number);
  return Math.min(Math.max(h * 60 + m, INICIO), FIN);
};

function Trozo({ desde, hasta, color }: { desde: string; hasta: string; color: string }) {
  const parte = (m: number) => `${((m - INICIO) / (FIN - INICIO)) * 100}%`;
  const [a, b] = [minutos(desde), minutos(hasta)];
  return (
    <span
      className="absolute inset-y-0"
      style={{
        left: parte(a),
        width: parte(b - a + INICIO),
        background: color,
      }}
    />
  );
}

/** El turno dibujado; el hueco es el descanso y el borde punteado, un día libre. */
function Tira({ jornada: j, color }: { jornada?: Jornada; color: string }) {
  if (!j) {
    return (
      <span
        aria-hidden="true"
        className="mt-1.5 block h-3 rounded-full border-2 border-dashed border-borde"
      />
    );
  }
  return (
    <span
      aria-hidden="true"
      className="relative mt-1.5 block h-3 overflow-hidden rounded-full bg-borde"
    >
      {j.descanso_desde && j.descanso_hasta ? (
        <>
          <Trozo desde={j.entrada} hasta={j.descanso_desde} color={color} />
          <Trozo desde={j.descanso_hasta} hasta={j.salida} color={color} />
        </>
      ) : (
        <Trozo desde={j.entrada} hasta={j.salida} color={color} />
      )}
    </span>
  );
}

export function Semana({
  jornadas,
  color,
  alTocar,
}: {
  jornadas: Jornada[];
  color: string;
  /** La pantalla de cada día; sin ella, la semana solo se lee. */
  alTocar?: (dia: number) => string;
}) {
  return (
    <ul className="border-t-2 border-borde">
      {DIAS.map((nombre, dia) => {
        const j = jornadas.find((x) => x.dia === dia);
        return (
          <Renglon key={nombre} a={alTocar?.(dia)}>
            <Titulo>{nombre}</Titulo>
            <span className="block text-sm text-suave">{j ? turno(j) : 'Libre'}</span>
            {j?.descanso_desde && j.descanso_hasta && (
              <span className="block text-sm text-suave">
                Descanso de {hora12(j.descanso_desde)} a {hora12(j.descanso_hasta)}
              </span>
            )}
            <Tira jornada={j} color={color} />
          </Renglon>
        );
      })}
    </ul>
  );
}
