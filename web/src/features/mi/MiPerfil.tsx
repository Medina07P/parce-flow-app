import { useState, type FormEvent } from 'react';
import { pedir } from '../../api/cliente';
import type { CuentaCliente, Yo } from '../../api/tipos';
import { Confirmar } from '../../componentes/Confirmar';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { BotonInstalar } from '../../instalar/BotonInstalar';
import { useSesion } from '../../sesion/contexto';
import { Formulario } from '../acceso/Formulario';
import { Citas } from './Citas';
import { CrearPerfil, ERRORES_CUENTA, NO_SE_PUDO } from './CrearPerfil';
import { MiCorte } from './MiCorte';
import { MiCumple } from './MiCumple';
import { useManifiesto } from './useManifiesto';
import { codigoDe, useMio } from './useMio';

/** `/mi`: las citas del cliente en todas las barberías y sus datos. */
export function MiPerfil() {
  const { usuario } = useSesion();
  useManifiesto('/manifest-cliente.webmanifest');
  if (usuario === undefined) return <Cargando />;
  if (!usuario) return <Formulario intro="Entra para guardar tus citas y ver tu historial." />;
  return <Perfil key={usuario.correo} />;
}

function Perfil() {
  const [cuenta, recargar] = useMio<CuentaCliente>('/mi/cuenta');
  if (cuenta.estado === 'cargando') return <Cargando />;
  if (cuenta.estado === 'error') {
    return cuenta.codigo === 'no_encontrada' ? (
      <CrearPerfil creada={recargar} />
    ) : (
      <AvisoError codigo={cuenta.codigo} reintentar={recargar} />
    );
  }
  return (
    <div className="space-y-8">
      <h1 className="text-3xl">Mi perfil</h1>
      <BotonInstalar />
      <Citas />
      <MiCorte />
      <MiCuenta cuenta={cuenta.datos} />
    </div>
  );
}

function MiCuenta({ cuenta }: { cuenta: CuentaCliente }) {
  const { auth } = useSesion();
  const [nombre, setNombre] = useState(cuenta.nombre);
  const [celular, setCelular] = useState(cuenta.celular ?? '');
  const [mensaje, setMensaje] = useState('');
  const [preguntando, setPreguntando] = useState(false);

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    setMensaje('');
    try {
      await pedir('/mi/cuenta', await auth.token(), {
        metodo: 'PUT',
        cuerpo: { nombre, celular, acepta: false },
      });
      setMensaje('Datos guardados.');
    } catch (error) {
      setMensaje(ERRORES_CUENTA[codigoDe(error)] ?? NO_SE_PUDO);
    }
  }

  async function eliminar() {
    setPreguntando(false);
    setMensaje('');
    try {
      const token = await auth.token();
      await pedir('/mi/cuenta', token, { metodo: 'DELETE' });
      // El acceso se borra solo si no es de ningún equipo.
      let deEquipo: boolean;
      try {
        const yo = await pedir<Yo>('/yo', token);
        deEquipo = yo.es_superadmin || yo.barberias.length > 0;
      } catch (error) {
        // Sin verificar el correo no se entra a ningún equipo. Ante la duda, no se borra.
        deEquipo = codigoDe(error) !== 'correo_sin_verificar';
      }
      await (deEquipo ? auth.salir() : auth.borrarUsuario());
    } catch {
      setMensaje('No se pudo eliminar. Intenta de nuevo en un momento.');
    }
  }

  return (
    <section className="space-y-3" aria-labelledby="mi-cuenta">
      <h2 id="mi-cuenta" className="text-2xl">
        Mi cuenta
      </h2>
      <form className="space-y-3" onSubmit={(e) => void guardar(e)}>
        <label className="block space-y-1 font-bold">
          <span>Nombre</span>
          <input
            className="campo"
            autoComplete="name"
            required
            maxLength={80}
            value={nombre}
            onChange={(e) => setNombre(e.target.value)}
          />
        </label>
        <label className="block space-y-1 font-bold">
          <span>Celular (opcional)</span>
          <input
            className="campo"
            type="tel"
            autoComplete="tel"
            value={celular}
            onChange={(e) => setCelular(e.target.value)}
          />
        </label>
        <button type="submit" className="boton w-full">
          Guardar
        </button>
      </form>
      <p role="status" className="empty:hidden">
        {mensaje}
      </p>
      <MiCumple />
      <button type="button" className="boton w-full" onClick={() => void auth.salir()}>
        Salir
      </button>
      <button
        type="button"
        className="min-h-11 w-full cursor-pointer text-peligro underline"
        onClick={() => setPreguntando(true)}
      >
        Eliminar mi cuenta
      </button>
      {preguntando && (
        <Confirmar
          titulo="¿Eliminar tu cuenta?"
          detalle="Se borran tu perfil y tu historial guardado. Las citas quedan en cada barbería. No se puede deshacer."
          si="Sí, eliminarla"
          confirmar={() => void eliminar()}
          volver={() => setPreguntando(false)}
        />
      )}
    </section>
  );
}
