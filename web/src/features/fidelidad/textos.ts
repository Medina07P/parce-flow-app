export const descuento = (porcentaje: number) =>
  porcentaje === 100 ? 'gratis' : `${porcentaje} % de descuento`;

export const premioEnPalabras = (porcentaje: number) =>
  porcentaje === 100 ? 'un servicio gratis' : `un ${porcentaje} % de descuento`;

export const cortesiaEnPalabras = (c: { descuento?: number | null; texto?: string | null }) =>
  c.texto ?? premioEnPalabras(c.descuento ?? 0);
