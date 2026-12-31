import { Marca } from './Marca';

/** La foto de portada y, montados sobre ella, el logo y el nombre de la barbería. */
export function PortadaConLogo({
  nombre,
  logo,
  portada,
}: {
  nombre: string;
  logo?: string | null;
  portada: string;
}) {
  return (
    <>
      <img
        src={`/v1/fotos/${portada}`}
        alt=""
        className="aspect-video w-full rounded-3xl border-2 border-texto object-cover"
      />
      <div className="relative -mt-11 flex items-start gap-3 px-3">
        <Marca nombre={nombre} logo={logo} grande />
        <h1 className="mt-10 min-w-0 text-3xl break-words">{nombre}</h1>
      </div>
    </>
  );
}
