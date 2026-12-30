import { Camera } from 'lucide-react';
import { useCallback, useState, type ChangeEvent, type FormEvent } from 'react';
import { ErrorApi } from '../../api/cliente';
import type { Album, Barbero, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Mensaje } from '../../componentes/Mensaje';
import { Renglon, Titulo } from '../../componentes/Renglon';
import { Tostada } from '../../componentes/Tostada';
import { Volver } from '../../componentes/Volver';
import { CopiarEnlace } from '../../componentes/CopiarEnlace';
import { ConBarberia } from '../panel/ConBarberia';
import { Avatar } from './Avatar';
import { ConFicha } from './ConFicha';
import { Especialidades } from './Especialidades';
import { Recorte } from './Recorte';

const REDES = [
  ['instagram', 'Instagram'],
  ['tiktok', 'TikTok'],
  ['youtube', 'YouTube'],
  ['facebook', 'Facebook'],
] as const;

export function Perfil() {
  return (
    <ConBarberia>
      {(barberia) => (
        <ConFicha barberia={barberia}>
          {({ barbero, delDueno }) => (
            <Editar key={barbero.id} barberia={barberia} inicial={barbero} delDueno={delDueno} />
          )}
        </ConFicha>
      )}
    </ConBarberia>
  );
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
  const { enviar, enviando, error, olvidar } = useEnvio();
  // La foto se cambia arriba y lo demás se guarda abajo: cada error sale donde se pulsó.
  const [enLaFoto, setEnLaFoto] = useState(false);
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
  const quitarAviso = useCallback(() => setAviso(''), []);
  const ruta = `/barberias/${barberia.id}/barberos/${barbero.id}`;
  const pagina = `/b/${barberia.slug}/con/${barbero.identificador}`;
  const [album] = useRecurso<Album>(`${ruta}/portafolio`);
  const portafolio = delDueno
    ? `/b/${barberia.slug}/barberos/${barbero.id}/perfil/portafolio`
    : `/b/${barberia.slug}/perfil/portafolio`;

  async function mandar(
    fin: string,
    metodo: 'PUT' | 'PATCH' | 'DELETE',
    mensaje: string,
    cuerpo?: unknown,
  ) {
    setAviso('');
    setEnLaFoto(fin === 'foto');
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
    olvidar();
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
    : `/b/${barberia.slug}/mas`;
  const falloFoto = ilegible ? new ErrorApi('imagen_no_valida') : enLaFoto ? error : null;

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
      <Volver a={volver}>{delDueno ? barbero.nombre : 'Más'}</Volver>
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
      <Mensaje error={falloFoto} />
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
      <ul className="border-borde border-t-2">
        <Renglon a={portafolio}>
          <Titulo>Portafolio</Titulo>
          {album.estado === 'listo' && (
            <span className="text-suave text-sm">
              {album.datos.publicaciones.length} de {album.datos.maximo} publicaciones
            </span>
          )}
        </Renglon>
      </ul>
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
        <Mensaje error={enLaFoto ? null : error} />
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          Guardar perfil
        </button>
      </form>
      <Tostada aviso={aviso} quitar={quitarAviso} />
    </section>
  );
}
