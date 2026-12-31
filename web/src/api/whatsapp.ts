/** Para números ya completos, con indicativo. El enlace no admite el `+`. */
export const enlaceE164 = (numero: string, texto: string) =>
  `https://wa.me/${numero.replace(/\D/g, '')}?text=${encodeURIComponent(texto)}`;

/** Diez dígitos que empiezan por 3 son de Colombia y les falta el indicativo. */
export function enlaceWhatsapp(numero: string, texto: string) {
  const completo = numero.length === 10 && numero.startsWith('3') ? `57${numero}` : numero;
  return enlaceE164(completo, texto);
}
