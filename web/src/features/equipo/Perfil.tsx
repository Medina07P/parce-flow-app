import { Camera } from 'lucide-react';
import { useState, type ChangeEvent, type FormEvent } from 'react';
import { Navigate, useParams } from 'react-router';
import { ErrorApi } from '../../api/cliente';
import type { Barbero, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Aviso, AvisoError, Cargando } from '../../componentes/Estados';
import { Hecho } from '../../componentes/Hecho';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { CopiarEnlace } from '../../componentes/CopiarEnlace';
import { ConBarberia } from '../panel/ConBarberia';
import { Avatar } from './Avatar';
import { Especialidades } from './Especialidades';
import { Recorte } from './Recorte';

const REDES = [
  ['instagram', 'Instagram'],
  ['tiktok', 'TikTok'],
  ['youtube', 'YouTube'],
  ['facebook', 'Facebook'],
] as const;

/** El dueño llega con el barbero en la dirección; el barbero, a su propia ficha. */
export function Perfil() {
  return <ConBarberia>{(barberia) => <Traer barberia={barberia} />}</ConBarberia>;
}

function Traer({ barberia }: { barberia: PanelBarberia }) {
  const { bid } = useParams();
  const [lista, reintentar] = useRecurso<Barbero[]>(`/barberias/${barberia.id}/barberos`);
  if (lista.estado === 'cargando') return <Cargando />;
  if (lista.estado === 'error') {
    return <AvisoError codigo={lista.codigo} reintentar={reintentar} />;
  }
  const barbero = lista.datos.find((b) => (bid ? b.id === bid : b.es_mio));
  if (!barbero) {
    if (bid) return <Navigate to={`/b/${barberia.slug}/panel`} replace />;
    return (
      <Aviso titulo="Aún no tienes ficha">
        <p>Pide al dueño que cree tu ficha de barbero.</p>
      </Aviso>
    );
  }
  return <Editar key={barbero.id} barberia={barberia} inicial={barbero} delDueno={!!bid} />;
}

function Editar({
  barberia,
  inicial,
  delDueno,
}: {
  barberia: PanelBarberia;
  inicial: Barbero;
  delDueno: boolean;
}) {
  const { enviar, enviando, error } = useEnvio();
  const [barbero, setBarbero] = useState(inicial);
  const [descripcion, setDescripcion] = useState(inicial.descripcion);
  const [especialidades, setEspecialidades] = useState(inicial.especialidades);
  const [redes, setRedes] = useState({
    instagram: inicial.instagram ?? '',
    tiktok: inicial.tiktok ?? '',
    youtube: inicial.youtube ?? '',
    facebook: inicial.facebook ?? '',
  });
  const [imagen, setImagen] = useState<ImageBitmap | null>(null);
  const [ilegible, setIlegible] = useState(false);
  const [aviso, setAviso] = useState('');
  const ruta = `/barberias/${barberia.id}/barberos/${barbero.id}`;
  const pagina = `/b/${barberia.slug}/con/${barbero.identificador}`;

  async function mandar(
    fin: string,
    metodo: 'PUT' | 'PATCH' | 'DELETE',
    mensaje: string,
    cuerpo?: unknown,
  ) {
    setAviso('');
    const guardado = await enviar<Barbero>(`${ruta}/${fin}`, { metodo, cuerpo });
    if (guardado) {
      setBarbero(guardado);
      setImagen(null);
      setAviso(mensaje);
    }
  }

  async function elegir(evento: ChangeEvent<HTMLInputElement>) {
    const archivo = evento.target.files?.[0];
    evento.target.value = '';
    if (!archivo) return;
    setAviso('');
    setIlegible(false);
    try {
      setImagen(await createImageBitmap(archivo));
    } catch {
      setIlegible(true);
    }
  }

  function guardar(evento: FormEvent) {
    evento.preventDefault();
    void mandar('perfil', 'PATCH', 'Perfil guardado.', {
      descripcion,
      especialidades,
      instagram: redes.instagram.trim() || null,
      tiktok: redes.tiktok.trim() || null,
      youtube: redes.youtube.trim() || null,
      facebook: redes.facebook.trim() || null,
    });
  }

  const volver = delDueno
    ? `/b/${barberia.slug}/barberos/${barbero.id}`
    : `/b/${barberia.slug}/panel`;
  const fallo = ilegible ? new ErrorApi('imagen_no_valida') : error;

  if (imagen) {
    return (
      <section className="space-y-4">
        <Recorte
          imagen={imagen}
          enviando={enviando}
          usar={(foto) => void mandar('foto', 'PUT', 'Foto guardada.', foto)}
          cancelar={() => setImagen(null)}
        />
        <Mensaje error={error} />
      </section>
    );
  }
  return (
    <section className="space-y-4">
      <Volver a={volver}>{delDueno ? barbero.nombre : barberia.nombre}</Volver>
      <h1 className="text-3xl">{delDueno ? `Perfil de ${barbero.nombre}` : 'Mi perfil'}</h1>
      <div className="flex flex-col items-center gap-3 text-center">
        <Avatar barbero={barbero} grande />
        <div className="flex flex-wrap justify-center gap-2">
          <label className="boton relative has-focus-visible:outline-3 has-focus-visible:outline-acento">
            <Camera aria-hidden size={18} />
            {barbero.foto ? 'Cambiar foto' : 'Subir foto'}
            <input
              type="file"
              accept="image/jpeg,image/png,image/webp"
              className="absolute inset-0 cursor-pointer opacity-0"
              onChange={(e) => void elegir(e)}
            />
          </label>
          {barbero.foto && (
            <button
              type="button"
              className="boton boton-peligro"
              disabled={enviando}
              onClick={() => void mandar('foto', 'DELETE', 'Foto quitada.')}
            >
              Quitar
            </button>
          )}
        </div>
        {!barbero.foto && (
          <p className="text-sm text-suave">
            Sin foto, el cliente ve {delDueno ? 'sus' : 'tus'} iniciales.
          </p>
        )}
      </div>
      <Mensaje error={fallo} />
      <Hecho aviso={aviso} />
      <section>
        <p className="text-sm text-suave">{delDueno ? 'Su' : 'Tu'} página</p>
        <p className="rounded-2xl border-2 border-borde bg-superficie px-3 py-2.5 break-all">
          {window.location.host}
          {pagina}
        </p>
        <div className="mt-2 space-y-2">
          <CopiarEnlace texto="Copiar enlace" ruta={pagina} />
          <a className="boton w-full" href={pagina} target="_blank" rel="noopener">
            Ver página
          </a>
        </div>
      </section>
      <form className="space-y-4" onSubmit={guardar}>
        <div>
          <label className="block font-bold">
            Descripción
            <textarea
              className="campo mt-1 py-2"
              rows={3}
              maxLength={160}
              aria-describedby="cuenta"
              value={descripcion}
              onChange={(e) => setDescripcion(e.target.value)}
            />
          </label>
          <p id="cuenta" className="mt-1 text-sm text-suave">
            {descripcion.length} de 160
          </p>
        </div>
        <Especialidades valor={especialidades} cambiar={setEspecialidades} />
        <fieldset className="space-y-3">
          <legend className="font-bold">Redes (opcionales)</legend>
          {REDES.map(([clave, nombre]) => (
            <label key={clave} className="block font-bold">
              {nombre}
              <input
                className="campo mt-1 font-normal"
                type="url"
                inputMode="url"
                placeholder="https://"
                maxLength={200}
                value={redes[clave]}
                onChange={(e) => setRedes((r) => ({ ...r, [clave]: e.target.value }))}
              />
            </label>
          ))}
        </fieldset>
        <p className="text-sm text-suave">
          Lo que pongas aquí lo ven tus clientes.
          {delDueno && ' Sube su foto solo si te autoriza.'}
        </p>
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          Guardar perfil
        </button>
      </form>
    </section>
  );
}
