import { useState, type FormEvent } from 'react';
import { claveNueva } from '../../api/clave';
import type { Barbero, Medio } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Hoja } from '../../componentes/Hoja';
import { Mensaje } from '../../componentes/Mensaje';
import { BotonesMedio } from './BotonesMedio';

export function HojaSalida({
  barberia,
  tipo,
  cerrar,
  hecho,
}: {
  barberia: string;
  tipo: 'vale' | 'gasto';
  cerrar: () => void;
  hecho: (aviso: string) => void;
}) {
  const { enviar, enviando, error } = useEnvio();
  const [barberos] = useRecurso<Barbero[]>(`/barberias/${barberia}/barberos`);
  const activos = barberos.estado === 'listo' ? barberos.datos.filter((b) => b.activo) : [];
  const [datos, setDatos] = useState({
    valor: '',
    medio: 'efectivo' as Medio,
    nota: '',
    barbero: '',
  });
  // Cambiar algo hace de este un envío distinto; reintentar lo mismo no duplica.
  const [clave, setClave] = useState(claveNueva);
  const poner = (cambio: Partial<typeof datos>) => {
    setDatos((d) => ({ ...d, ...cambio }));
    setClave(claveNueva());
  };
  const barbero = datos.barbero || (activos.length === 1 ? activos[0].id : '');
  const titulo = tipo === 'vale' ? 'Nuevo vale' : 'Nuevo gasto';

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    const quedo = await enviar(`/barberias/${barberia}/caja/salidas`, {
      metodo: 'POST',
      cuerpo: {
        clave,
        tipo,
        barbero_id: tipo === 'vale' ? barbero : null,
        valor: Number(datos.valor),
        medio: datos.medio,
        nota: datos.nota.trim() || null,
      },
      espera: 15000,
    });
    if (quedo !== null) hecho(tipo === 'vale' ? 'Vale anotado.' : 'Gasto anotado.');
  }

  return (
    <Hoja titulo={titulo} cerrar={cerrar}>
      <h2 className="text-xl">{titulo}</h2>
      <form className="space-y-3" onSubmit={(e) => void guardar(e)}>
        {tipo === 'vale' && (
          <label className="block font-bold">
            Barbero
            <select
              className="campo mt-1"
              required
              value={barbero}
              onChange={(e) => poner({ barbero: e.target.value })}
            >
              <option value="">Elige uno</option>
              {activos.map((b) => (
                <option key={b.id} value={b.id}>
                  {b.nombre}
                </option>
              ))}
            </select>
          </label>
        )}
        <label className="block font-bold">
          Valor
          <input
            data-foco
            className="campo mt-1"
            type="number"
            inputMode="numeric"
            min={1}
            required
            value={datos.valor}
            onChange={(e) => poner({ valor: e.target.value })}
          />
        </label>
        <BotonesMedio
          elegido={datos.medio}
          ocupado={enviando}
          elegir={(medio) => poner({ medio })}
        />
        <label className="block font-bold">
          Nota (opcional)
          <input
            className="campo mt-1"
            maxLength={100}
            value={datos.nota}
            onChange={(e) => poner({ nota: e.target.value })}
          />
        </label>
        <Mensaje error={error} />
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
