/** La marca de parce-flow: tres barras de la chiva. No cambia con la paleta de ninguna barbería. */
export function Logo({ pequeno }: { pequeno?: boolean }) {
  const lado = pequeno ? 16 : 22;
  return (
    <span className="flex items-center gap-2">
      <svg aria-hidden="true" width={lado} height={lado} viewBox="0 0 22 22">
        <rect x="1" y="3" width="20" height="4" rx="2" fill="#ffc21a" />
        <rect x="1" y="9" width="14" height="4" rx="2" fill="#6d8bff" />
        <rect x="1" y="15" width="8" height="4" rx="2" fill="#e0393e" />
      </svg>
      <span
        className={`font-titulo font-extrabold tracking-tight text-texto ${pequeno ? 'text-sm' : 'text-lg'}`}
      >
        parce-flow
      </span>
    </span>
  );
}
