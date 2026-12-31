export const descuento = (porcentaje: number) =>
  porcentaje === 100 ? 'gratis' : `${porcentaje} % de descuento`;
