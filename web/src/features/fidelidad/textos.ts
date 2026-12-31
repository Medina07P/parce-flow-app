export const descuento = (porcentaje: number) =>
  porcentaje === 100 ? 'gratis' : `${porcentaje} % de descuento`;

export const premioEnPalabras = (porcentaje: number) =>
  porcentaje === 100 ? 'un servicio gratis' : `un ${porcentaje} % de descuento`;
