import type { DiaAgenda } from '../../api/tipos';
import { pesos } from '../reserva/textos';

export function Resumen({ resumen, moneda }: { resumen: DiaAgenda['resumen']; moneda: string }) {
  const datos: [string, string | number][] = [
    ['Citas', resumen.citas],
    ['Por confirmar', resumen.por_confirmar],
    ['Atendidas', resumen.atendidas],
    // Los ingresos solo le llegan al dueño.
    ...(resumen.ingresos == null
      ? []
      : ([['Ingresos', pesos(resumen.ingresos, moneda)]] as [string, string][])),
  ];
  return (
    <dl className="flex flex-wrap justify-between gap-x-4 gap-y-2 border-y-2 border-borde py-2">
      {datos.map(([titulo, valor]) => (
        <div key={titulo} className="flex flex-col-reverse">
          <dt className="text-sm text-suave">{titulo}</dt>
          <dd className="font-titulo text-xl leading-tight font-extrabold whitespace-nowrap tabular-nums">
            {valor}
          </dd>
        </div>
      ))}
    </dl>
  );
}
