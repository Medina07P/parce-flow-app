/** Las dos primeras iniciales del nombre, como la tabla de destino de una chiva. */
export function Iniciales({ nombre }: { nombre: string }) {
  const palabras = nombre.trim().split(/\s+/);
  const ultima = palabras[palabras.length - 1];
  const texto = /^\d+$/.test(ultima)
    ? ultima.slice(0, 2)
    : palabras
        .slice(0, 2)
        .map((palabra) => palabra[0])
        .join('')
        .toUpperCase();
  return (
    <span
      aria-hidden="true"
      className="font-titulo grid size-15 shrink-0 place-items-center rounded-2xl bg-chiva-amarillo text-2xl font-extrabold text-[#16213a]"
    >
      {texto}
    </span>
  );
}
