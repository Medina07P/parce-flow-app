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

/** «2026-12-12» se lee «12 de diciembre»; de otro año, lo dice. */
export function diaLargo(fecha: string) {
  const [ano, mes, dia] = fecha.split('-').map(Number);
  const texto = `${dia} de ${MESES[mes - 1]}`;
  return ano === new Date().getFullYear() ? texto : `${texto} de ${ano}`;
}
