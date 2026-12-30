import { Camera, ChevronLeft, Play } from 'lucide-react';
import { useCallback, useState } from 'react';
import { ErrorApi } from '../../api/cliente';
import type { Album, PanelBarberia, PublicacionPortafolio } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { Confirmar } from '../../componentes/Confirmar';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Tostada } from '../../componentes/Tostada';
import { Mensaje } from '../../componentes/Mensaje';
import { Volver } from '../../componentes/Volver';
import { ConFicha, type Ficha } from '../equipo/ConFicha';
import { ConBarberia } from '../panel/ConBarberia';
import { Consentimiento } from './Consentimiento';
import { ElegirImagen } from './ElegirImagen';
import { Muro } from './Muro';
import { PublicarFoto, PublicarVideo } from './Publicar';

export function Portafolio() {
  return (
    <ConBarberia>
      {(barberia) => (
        <ConFicha barberia={barberia}>
          {(ficha) => <Traer key={ficha.barbero.id} barberia={barberia} ficha={ficha} />}
        </ConFicha>
      )}
    </ConBarberia>
  );
}

function Traer({ barberia, ficha }: { barberia: PanelBarberia; ficha: Ficha }) {
  const ruta = `/barberias/${barberia.id}/barberos/${ficha.barbero.id}/portafolio`;
  const [album, reintentar] = useRecurso<Album>(ruta);
  if (album.estado === 'cargando') return <Cargando />;
  if (album.estado === 'error') {
    return <AvisoError codigo={album.codigo} reintentar={reintentar} />;
  }
  const perfil = ficha.delDueno
    ? { a: `/b/${barberia.slug}/barberos/${ficha.barbero.id}/perfil` }
    : { a: `/b/${barberia.slug}/perfil` };
  return (
    <Editar
      ruta={ruta}
      inicial={album.datos}
      volver={{
        ...perfil,
        texto: ficha.delDueno ? `Perfil de ${ficha.barbero.nombre}` : 'Mi perfil',
      }}
    />
  );
}

type Paso =
  | { en: 'permiso'; luego: 'foto' | 'video' }
  | { en: 'foto'; imagen: ImageBitmap | null }
  | { en: 'video' };

function Editar({
  ruta,
  inicial,
  volver,
}: {
  ruta: string;
  inicial: Album;
  volver: { a: string; texto: string };
}) {
  const { enviar, error, olvidar } = useEnvio();
  const [album, setAlbum] = useState(inicial);
  const [paso, setPaso] = useState<Paso | null>(null);
  const [acepto, setAcepto] = useState(false);
  const [quitando, setQuitando] = useState<PublicacionPortafolio | null>(null);
  const [aviso, setAviso] = useState('');
  const quitarAviso = useCallback(() => setAviso(''), []);
  const [ilegible, setIlegible] = useState(false);
  const faltaPermiso = !album.permiso_confirmado && !acepto;
  const lleno = album.publicaciones.length >= album.maximo;

  function ir(siguiente: Paso) {
    setAviso('');
    setIlegible(false);
    olvidar();
    setPaso(siguiente);
  }

  const abrir = (luego: 'foto' | 'video') =>
    ir(
      faltaPermiso
        ? { en: 'permiso', luego }
        : luego === 'foto'
          ? { en: 'foto', imagen: null }
          : { en: 'video' },
    );

  function publicada(nuevo: Album) {
    setAlbum(nuevo);
    setPaso(null);
    setAviso('Publicada');
  }

  async function quitar(publicacion: PublicacionPortafolio) {
    setQuitando(null);
    setAviso('');
    const nuevo = await enviar<Album>(`${ruta}/${publicacion.id}`, { metodo: 'DELETE' });
    if (nuevo) {
      setAlbum(nuevo);
      setAviso('Publicación quitada.');
    }
  }

  if (paso) {
    const acepta = !album.permiso_confirmado;
    return (
      <section className="space-y-4">
        <button
          type="button"
          className="text-acento inline-flex min-h-11 cursor-pointer items-center gap-1 font-bold"
          onClick={() => setPaso(null)}
        >
          <ChevronLeft aria-hidden size={18} />
          Portafolio
        </button>
        {paso.en === 'permiso' && (
          <Consentimiento
            aceptar={() => {
              setAcepto(true);
              ir(paso.luego === 'foto' ? { en: 'foto', imagen: null } : { en: 'video' });
            }}
          />
        )}
        {paso.en === 'foto' && (
          <PublicarFoto ruta={ruta} acepta={acepta} hecho={publicada} inicial={paso.imagen} />
        )}
        {paso.en === 'video' && <PublicarVideo ruta={ruta} acepta={acepta} hecho={publicada} />}
      </section>
    );
  }

  return (
    <section className="space-y-4">
      <Volver a={volver.a}>{volver.texto}</Volver>
      <div className="flex items-baseline justify-between gap-3">
        <h1 className="text-3xl">Portafolio</h1>
        <span className="text-suave font-bold whitespace-nowrap tabular-nums">
          {album.publicaciones.length} de {album.maximo}
        </span>
      </div>
      {lleno ? (
        <p className="border-borde bg-superficie rounded-2xl border-2 p-4">
          Tienes las {album.maximo} publicaciones. Quita una para subir otra.
        </p>
      ) : (
        <div className="grid grid-cols-2 gap-2">
          {faltaPermiso ? (
            <button type="button" className="boton-principal" onClick={() => abrir('foto')}>
              <Camera aria-hidden size={18} />
              Subir foto
            </button>
          ) : (
            <ElegirImagen
              texto="Subir foto"
              principal
              elegida={(imagen) => ir({ en: 'foto', imagen })}
              ilegible={() => setIlegible(true)}
            />
          )}
          <button type="button" className="boton px-2" onClick={() => abrir('video')}>
            <Play aria-hidden size={16} />
            Agregar video
          </button>
        </div>
      )}
      <Mensaje error={ilegible ? new ErrorApi('imagen_no_valida') : error} />
      {album.publicaciones.length > 0 ? (
        <Muro publicaciones={album.publicaciones} alQuitar={setQuitando} />
      ) : (
        <div className="border-borde bg-superficie space-y-2 rounded-2xl border-2 p-4 text-center">
          <h2 className="text-xl">Muestra tu primer corte</h2>
          <p className="text-suave">
            Las fotos que subas salen en tu página y ayudan a que te elijan.
          </p>
        </div>
      )}
      {quitando && (
        <Confirmar
          titulo="¿Quitar esta publicación?"
          detalle="Deja de verse en la página y se borra su archivo. No se puede deshacer."
          si="Quitar publicación"
          no="Conservar"
          confirmar={() => void quitar(quitando)}
          volver={() => setQuitando(null)}
        />
      )}
      <Tostada aviso={aviso} quitar={quitarAviso} />
    </section>
  );
}
