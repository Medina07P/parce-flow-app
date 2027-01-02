import { useRef, useState, type FormEvent } from 'react';
import { claveNueva } from '../../api/clave';
import type { FichaCliente } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';

interface Props {
  ruta: string;
  cliente: FichaCliente;
  cerrar: () => void;
  guardado: () => void;
}

export function EditarCliente({ ruta, cliente, cerrar, guardado }: Props) {
  const [datos, setDatos] = useState({
    nombre: cliente.nombre,
    apellido: cliente.apellido,
    // Un celular de Colombia se edita como se dicta, sin el +57.
    celular: cliente.celular.replace(/^\+57(?=3\d{9}$)/, ''),
  });
  const { enviar, enviando, error } = useEnvio();
  const clave = useRef('');

  const cambiar = (dato: Partial<typeof datos>) => {
    clave.current = '';
    setDatos({ ...datos, ...dato });
  };

  async function guardar(e: FormEvent) {
    e.preventDefault();
    clave.current ||= claveNueva();
    const quedo = await enviar(
      ruta,
      { metodo: 'PUT', cuerpo: datos, cabeceras: { 'Idempotency-Key': clave.current } },
      // Sin conexión no se sabe si llegó: el reintento lleva la misma clave.
      (fallo) => fallo.codigo !== 'sin_conexion' && (clave.current = ''),
    );
    if (quedo) guardado();
  }

  return (
    <Hoja titulo="Editar cliente" cerrar={cerrar}>
      <h2 className="text-xl">Editar cliente</h2>
      <form className="space-y-3" onSubmit={(e) => void guardar(e)}>
        <Mensaje error={error} />
        <label className="block font-bold">
          Nombre
          <input
            className="campo mt-1 block"
            required
            maxLength={80}
            autoComplete="off"
            value={datos.nombre}
            onChange={(e) => cambiar({ nombre: e.target.value })}
          />
        </label>
        <label className="block font-bold">
          Apellido
          <input
            className="campo mt-1 block"
            maxLength={80}
            autoComplete="off"
            value={datos.apellido}
            onChange={(e) => cambiar({ apellido: e.target.value })}
          />
        </label>
        <label className="block font-bold">
          Celular
          <input
            className="campo mt-1 block"
            type="tel"
            inputMode="tel"
            required
            maxLength={20}
            autoComplete="off"
            value={datos.celular}
            onChange={(e) => cambiar({ celular: e.target.value })}
          />
        </label>
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          Guardar
        </button>
        <button type="button" className="boton w-full" onClick={cerrar}>
          Cancelar
        </button>
      </form>
    </Hoja>
  );
}
