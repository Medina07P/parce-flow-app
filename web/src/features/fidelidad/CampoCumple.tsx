export interface Cumple {
  dia: number;
  mes: number;
}

const MESES = [
  'enero',
  'febrero',
  'marzo',
  'abril',
  'mayo',
  'junio',
  'julio',
  'agosto',
  'septiembre',
  'octubre',
  'noviembre',
  'diciembre',
];
const DIAS = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];

/** Día y mes, sin año. Sin ninguno elegido vale `null`. */
export function CampoCumple({
  valor,
  cambiar,
}: {
  valor: Cumple | null;
  cambiar: (valor: Cumple | null) => void;
}) {
  const { dia, mes } = valor ?? { dia: 0, mes: 0 };
  const elegir = (nuevo: Cumple) => cambiar(nuevo.dia || nuevo.mes ? nuevo : null);
  return (
    <div className="grid grid-cols-2 gap-2">
      <label className="block min-w-0 font-bold">
        Día
        <select
          className="campo mt-1"
          value={dia}
          onChange={(e) => elegir({ dia: Number(e.target.value), mes })}
        >
          <option value={0}>Sin elegir</option>
          {Array.from({ length: mes ? DIAS[mes - 1] : 31 }, (_, i) => (
            <option key={i + 1} value={i + 1}>
              {i + 1}
            </option>
          ))}
        </select>
      </label>
      <label className="block min-w-0 font-bold">
        Mes
        <select
          className="campo mt-1"
          value={mes}
          onChange={(e) => elegir({ dia, mes: Number(e.target.value) })}
        >
          <option value={0}>Sin elegir</option>
          {MESES.map((nombre, i) => (
            <option key={nombre} value={i + 1}>
              {nombre}
            </option>
          ))}
        </select>
      </label>
    </div>
  );
}
