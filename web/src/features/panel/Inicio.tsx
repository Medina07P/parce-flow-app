import { ChevronRight } from 'lucide-react';
import { Link, Navigate } from 'react-router';
import type { Yo } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { Aviso, AvisoError, Cargando } from '../../componentes/Estados';
import { Iniciales } from '../../componentes/Iniciales';

/** Decide a dónde va cada persona después de entrar. */
export function Inicio() {
  const [yo, reintentar] = useRecurso<Yo>('/yo');
  if (yo.estado === 'cargando') return <Cargando />;
  if (yo.estado === 'error') return <AvisoError codigo={yo.codigo} reintentar={reintentar} />;

  const { es_superadmin, barberias, correo } = yo.datos;
  if (es_superadmin) return <Navigate to="/admin" replace />;
  if (barberias.length === 0) {
    return (
      <Aviso titulo="Aún no tienes barbería">
        <p>
          <span className="break-all">{correo}</span> no tiene ninguna. Créala o pide una invitación al dueño.
        </p>
        <Link className="boton-principal w-full" to="/crear">
          Crear mi barbería
        </Link>
        <Link className="boton w-full" to="/mi">
          Ir a mi perfil de cliente
        </Link>
      </Aviso>
    );
  }
  if (barberias.length === 1) {
    return <Navigate to={`/b/${barberias[0].slug}/panel`} replace />;
  }
  return (
    <section className="space-y-3">
      <h1 className="text-3xl">Elige una barbería</h1>
      {barberias.map((b) => (
        <Link
          key={b.id}
          className="tarjeta flex items-center gap-4 p-4"
          to={`/b/${b.slug}/panel`}
        >
          <Iniciales nombre={b.nombre} />
          <h2 className="text-xl">{b.nombre}</h2>
          <ChevronRight aria-hidden className="ml-auto" />
        </Link>
      ))}
    </section>
  );
}
