import { Download } from 'lucide-react';
import { useState } from 'react';
import { ErrorApi, pedirArchivo } from '../../api/cliente';
import type { PanelBarberia } from '../../api/tipos';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { useSesion } from '../../sesion/contexto';

/** Todos los clientes en un archivo para hoja de cálculo (spec 29). */
export function DescargarLista({ barberia }: { barberia: PanelBarberia }) {
  const { auth } = useSesion();
  const [abierta, setAbierta] = useState(false);
  const [bajando, setBajando] = useState(false);
  const [error, setError] = useState<ErrorApi | null>(null);

  const cerrar = () => {
    setError(null);
    setAbierta(false);
  };

  async function descargar() {
    setBajando(true);
    setError(null);
    try {
      const archivo = await pedirArchivo(
        `/barberias/${barberia.id}/clientes/exportar`,
        await auth.token(),
      );
      const enlace = document.createElement('a');
      enlace.href = URL.createObjectURL(archivo);
      enlace.download = `clientes-${barberia.slug}.csv`;
      enlace.click();
      URL.revokeObjectURL(enlace.href);
      cerrar();
    } catch (fallo) {
      setError(fallo instanceof ErrorApi ? fallo : new ErrorApi('sin_conexion'));
    } finally {
      setBajando(false);
    }
  }

  return (
    <>
      <button type="button" className="boton w-full" onClick={() => setAbierta(true)}>
        <Download aria-hidden size={18} />
        Descargar lista
      </button>
      {abierta && (
        <Hoja titulo="Descargar lista" cerrar={cerrar}>
          <h2 className="text-xl">Descargar lista</h2>
          <p>
            El archivo tiene datos personales de tus clientes. Guárdalo bien y úsalo solo para
            atenderlos.
          </p>
          <Mensaje error={error} />
          <button
            type="button"
            className="boton-principal w-full"
            disabled={bajando}
            onClick={() => void descargar()}
          >
            Descargar
          </button>
          <button type="button" data-foco className="boton w-full" onClick={cerrar}>
            Cancelar
          </button>
        </Hoja>
      )}
    </>
  );
}
