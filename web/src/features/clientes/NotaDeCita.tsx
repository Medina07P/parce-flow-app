import { pedir } from '../../api/cliente';
import type { NotaCliente } from '../../api/tipos';
import { useRecurso } from '../../api/useRecurso';
import { useSesion } from '../../sesion/contexto';
import { NotaGustos } from './NotaGustos';

interface Props {
  barberia: string;
  cita: string;
  nombre: string;
}

/** Los gustos del cliente, en la hoja de su cita. Sin ficha no se muestra nada. */
export function NotaDeCita({ barberia, cita, nombre }: Props) {
  const { auth } = useSesion();
  const ruta = `/barberias/${barberia}/citas/${cita}/nota`;
  const [nota] = useRecurso<NotaCliente>(ruta);
  if (nota.estado !== 'listo' || !nota.datos.con_ficha) return null;
  return (
    <NotaGustos
      ruta={ruta}
      nota={nota.datos}
      nombre={nombre}
      pedirNota={async () => pedir<NotaCliente>(ruta, await auth.token())}
      guardada={() => {}}
    />
  );
}
