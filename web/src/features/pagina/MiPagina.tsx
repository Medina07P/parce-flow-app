import { ExternalLink } from 'lucide-react';
import { useCallback, useState, type FormEvent } from 'react';
import { Navigate } from 'react-router';
import type { MiPaginaDatos, PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { Tostada } from '../../componentes/Tostada';
import { Volver } from '../../componentes/Volver';
import { ConBarberia } from '../panel/ConBarberia';
import { Compartir } from './Compartir';
import { ElegirFondo } from './ElegirFondo';
import { Imagen, LOGO, PORTADA } from './Imagen';
import { Muestras } from './Muestras';

const REDES = [
  ['instagram', 'Instagram'],
  ['tiktok', 'TikTok'],
  ['youtube', 'YouTube'],
  ['facebook', 'Facebook'],
] as const;

export function MiPagina() {
  return <ConBarberia>{(barberia) => <Cargar barberia={barberia} />}</ConBarberia>;
}

function Cargar({ barberia }: { barberia: PanelBarberia }) {
  if (barberia.rol !== 'dueno') return <Navigate to={`/b/${barberia.slug}/mas`} replace />;
  return <Traer barberia={barberia} />;
}

function Traer({ barberia }: { barberia: PanelBarberia }) {
  const [pagina, reintentar] = useRecurso<MiPaginaDatos>(`/barberias/${barberia.id}/pagina`);
  if (pagina.estado === 'cargando') return <Cargando />;
  if (pagina.estado === 'error') {
    return <AvisoError codigo={pagina.codigo} reintentar={reintentar} />;
  }
  return <Editar barberia={barberia} inicial={pagina.datos} />;
}

function Editar({ barberia, inicial }: { barberia: PanelBarberia; inicial: MiPaginaDatos }) {
  const { enviar, enviando, error } = useEnvio();
  const [datos, setDatos] = useState({
    descripcion: inicial.descripcion,
    direccion: inicial.direccion,
    mapa: inicial.mapa ?? '',
    instagram: inicial.instagram ?? '',
    tiktok: inicial.tiktok ?? '',
    youtube: inicial.youtube ?? '',
    facebook: inicial.facebook ?? '',
    paleta: inicial.paleta,
    fondo: inicial.fondo ?? '',
  });
  const [imagenes, setImagenes] = useState({ logo: inicial.logo, portada: inicial.portada });
  const [aviso, setAviso] = useState('');
  const quitarAviso = useCallback(() => setAviso(''), []);
  const ruta = `/barberias/${barberia.id}/pagina`;
  const cambiar = (cambio: Partial<typeof datos>) => setDatos((d) => ({ ...d, ...cambio }));
  const oNada = (texto: string) => texto.trim() || null;
  function cambioImagen(pagina: MiPaginaDatos, texto: string) {
    setImagenes({ logo: pagina.logo, portada: pagina.portada });
    setAviso(texto);
  }

  async function guardar(evento: FormEvent) {
    evento.preventDefault();
    setAviso('');
    const guardada = await enviar<MiPaginaDatos>(ruta, {
      metodo: 'PATCH',
      cuerpo: {
        descripcion: datos.descripcion,
        direccion: datos.direccion,
        mapa: oNada(datos.mapa),
        instagram: oNada(datos.instagram),
        tiktok: oNada(datos.tiktok),
        youtube: oNada(datos.youtube),
        facebook: oNada(datos.facebook),
        paleta: datos.paleta,
        fondo: oNada(datos.fondo),
      },
    });
    if (guardada) setAviso('Página guardada.');
  }

  return (
    <section className="space-y-4">
      <Volver a={`/b/${barberia.slug}/mas`}>Más</Volver>
      <h1 className="text-3xl">Mi página</h1>
      <a className="boton w-full" href={`/b/${barberia.slug}`} target="_blank" rel="noopener">
        <ExternalLink aria-hidden size={18} />
        Ver página
      </a>
      <Compartir nombre={barberia.nombre} slug={barberia.slug} />
      <Imagen clase={LOGO} ruta={ruta} url={imagenes.logo} cambio={cambioImagen} />
      <Imagen clase={PORTADA} ruta={ruta} url={imagenes.portada} cambio={cambioImagen} />
      <form noValidate className="space-y-4" onSubmit={(e) => void guardar(e)}>
        <div>
          <label className="block font-bold">
            Descripción
            <textarea
              className="campo mt-1 py-2"
              rows={3}
              maxLength={200}
              placeholder="Qué hace especial a tu barbería"
              aria-describedby="cuenta-local"
              value={datos.descripcion}
              onChange={(e) => cambiar({ descripcion: e.target.value })}
            />
          </label>
          <p id="cuenta-local" className="mt-1 text-sm text-suave">
            {datos.descripcion.length} de 200
          </p>
        </div>
        <label className="block font-bold">
          Dirección
          <input
            className="campo mt-1"
            maxLength={120}
            value={datos.direccion}
            onChange={(e) => cambiar({ direccion: e.target.value })}
          />
        </label>
        <div>
          <label className="block font-bold">
            Enlace al mapa
            <input
              className="campo mt-1"
              type="url"
              inputMode="url"
              placeholder="https://"
              maxLength={300}
              aria-describedby="ayuda-mapa"
              value={datos.mapa}
              onChange={(e) => cambiar({ mapa: e.target.value })}
            />
          </label>
          <p id="ayuda-mapa" className="mt-1 text-sm text-suave">
            En Google Maps o Waze, toca Compartir y pega aquí el enlace.
          </p>
        </div>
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
                value={datos[clave]}
                onChange={(e) => cambiar({ [clave]: e.target.value })}
              />
            </label>
          ))}
        </fieldset>
        <Muestras valor={datos.paleta} cambiar={(paleta) => cambiar({ paleta })} />
        <ElegirFondo valor={datos.fondo} cambiar={(fondo) => cambiar({ fondo })} />
        <Mensaje error={error} />
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          Guardar página
        </button>
      </form>
      <Tostada aviso={aviso} quitar={quitarAviso} />
    </section>
  );
}
