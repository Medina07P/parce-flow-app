/** La franja pintada de la chiva: la firma visual de parce-flow. */
export function Franja() {
  return (
    <svg data-franja className="block h-[22px] w-full" aria-hidden="true">
      <rect width="100%" height="6" fill="var(--chiva-amarillo)" />
      <rect y="6" width="100%" height="4" fill="var(--chiva-azul)" />
      <rect y="10" width="100%" height="4" fill="var(--chiva-rojo)" />
      <pattern id="greca" width="16" height="8" y="14" patternUnits="userSpaceOnUse">
        <path d="M0 0h16L8 8Z" fill="var(--chiva-verde)" />
      </pattern>
      <rect y="14" width="100%" height="8" fill="url(#greca)" />
    </svg>
  );
}
