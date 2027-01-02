import { useSearchParams } from 'react-router';
import type { PublicacionPortafolio } from '../../api/tipos';
import { Muro } from '../portafolio/Muro';

/** «Sus trabajos»: el muro que se ve antes de reservar. */
export function Trabajos({ publicaciones }: { publicaciones: PublicacionPortafolio[] }) {
  const [, setBusqueda] = useSearchParams();
  if (publicaciones.length === 0) return null;
  return (
    <section className="space-y-2.5">
      <h2 className="text-xl">Sus trabajos</h2>
      {/* En la dirección, para que «atrás» del teléfono vuelva al muro. */}
      <Muro publicaciones={publicaciones} alTocar={(p) => setBusqueda({ trabajo: p.id })} />
    </section>
  );
}
