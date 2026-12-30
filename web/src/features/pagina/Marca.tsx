/** El logo de la barbería o, sin él, sus iniciales. Es decorativo: el nombre va al lado. */
export function Marca({
  nombre,
  logo,
  grande,
}: {
  nombre: string;
  logo?: string | null;
  grande?: boolean;
}) {
  const forma = grande
    ? 'size-18 rounded-2xl border-2 border-texto text-2xl'
    : 'size-11 rounded-xl';
  if (logo) {
    return <img src={`/v1/fotos/${logo}`} alt="" className={`shrink-0 object-cover ${forma}`} />;
  }
  return (
    <span
      aria-hidden="true"
      className={`grid shrink-0 place-items-center bg-(--marca-fondo) font-titulo font-extrabold text-(--marca-texto) ${forma}`}
    >
      {nombre
        .split(/\s+/)
        .slice(0, 2)
        .map((p) => p[0])
        .join('')
        .toUpperCase()}
    </span>
  );
}
