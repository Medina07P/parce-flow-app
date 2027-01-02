import { useEffect, useState } from 'react';
import type { ClienteFila, ListaClientes, PanelBarberia } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { Volver } from '../../componentes/Volver';
import { celularLegible } from '../agenda/textos';
import { Cumpleanos } from '../fidelidad/Cumpleanos';
import { ConBarberia } from '../panel/ConBarberia';
import { DescargarLista } from './DescargarLista';
import { diaLargo } from './textos';

/** Lo que se espera a que se deje de escribir antes de buscar. */
const PAUSA_MS = 250;

export function Clientes() {
  return <ConBarberia>{(barberia) => <Lista barberia={barberia} />}</ConBarberia>;
}

function Lista({ barberia }: { barberia: PanelBarberia }) {
  const [escrito, setEscrito] = useState('');
  // Cada página es su propio pedido; «Ver más» agrega una.
  const [{ buscar, paginas }, setPedido] = useState({ buscar: '', paginas: 1 });
  useEffect(() => {
    const espera = setTimeout(() => {
      const buscar = escrito.trim();
      setPedido((antes) => (antes.buscar === buscar ? antes : { buscar, paginas: 1 }));
    }, PAUSA_MS);
    return () => clearTimeout(espera);
  }, [escrito]);

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      <h1 className="text-2xl">Clientes</h1>
      <Cumpleanos barberia={barberia} />
      <DescargarLista barberia={barberia} />
      <label className="block space-y-1 font-bold">
        Buscar por nombre o celular
        <input
          type="search"
          className="campo"
          maxLength={80}
          autoComplete="off"
          value={escrito}
          onChange={(e) => setEscrito(e.target.value)}
        />
      </label>
      <div className="space-y-2">
        {Array.from({ length: paginas }, (_, i) => (
          <Pagina
            key={`${buscar}:${i}`}
            barberia={barberia}
            buscar={buscar}
            pagina={i + 1}
            mas={i === paginas - 1 ? () => setPedido({ buscar, paginas: i + 2 }) : undefined}
          />
        ))}
      </div>
    </section>
  );
}

interface PropsPagina {
  barberia: PanelBarberia;
  buscar: string;
  pagina: number;
  /** Solo la última ofrece traer otra. */
  mas?: () => void;
}

function Pagina({ barberia, buscar, pagina, mas }: PropsPagina) {
  const [lista, reintentar] = useRecurso<ListaClientes>(
    `/barberias/${barberia.id}/clientes?buscar=${encodeURIComponent(buscar)}&pagina=${pagina}`,
  );
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  if (lista.estado === 'cargando') return <Cargando />;
  const { clientes, hay_mas } = lista.datos;
  if (clientes.length === 0 && pagina === 1) {
    return buscar ? (
      <p className="text-suave break-words">
        Ningún cliente coincide con «{buscar}». Prueba con el celular.
      </p>
    ) : (
      <div className="tarjeta space-y-1 p-4">
        <p className="font-bold">Todavía no hay clientes.</p>
        <p className="text-suave">
          La ficha se crea sola cuando alguien reserva o cuando agendas con su celular.
        </p>
      </div>
    );
  }
  return (
    <>
      <ul className="space-y-2">
        {clientes.map((c) => (
          <Fila key={c.id} slug={barberia.slug} cliente={c} />
        ))}
      </ul>
      {hay_mas && mas && (
        <button type="button" className="boton mt-4 w-full" onClick={mas}>
          Ver más clientes
        </button>
      )}
    </>
  );
}

function Fila({ slug, cliente: c }: { slug: string; cliente: ClienteFila }) {
  const visita = c.ultima_visita ? `vino el ${diaLargo(c.ultima_visita)}` : 'todavía sin visitas';
  const detalle = `${celularLegible(c.celular)} · ${visita}`;
  return (
    <Renglon a={`/b/${slug}/clientes/${c.id}`}>
      <Titulo>
        {c.nombre} {c.apellido}
      </Titulo>
      <span className="text-sm text-suave">{detalle}</span>
    </Renglon>
  );
}
