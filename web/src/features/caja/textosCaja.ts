import type { Medio, Movimiento } from '../../api/tipos';

export const tituloDe = (m: Movimiento) => {
  if (m.tipo === 'gasto') return 'Gasto';
  return m.tipo === 'vale' ? `Vale · ${m.barbero}` : `Pago a ${m.barbero}`;
};

export const detalleDe = (m: Movimiento, cuando: string, medios: [Medio, string][]) =>
  [cuando, medios.find(([codigo]) => codigo === m.medio)?.[1], m.nota].filter(Boolean).join(' · ');
