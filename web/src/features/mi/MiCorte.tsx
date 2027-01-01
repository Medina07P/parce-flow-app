import { Trash2 } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { pedir } from '../../api/cliente';
import type { Corte } from '../../api/tipos';
import { FotoPrivada } from '../../componentes/FotoPrivada';
import { useSesion } from '../../sesion/contexto';
import { ElegirImagen } from '../portafolio/ElegirImagen';
import { reducir } from '../portafolio/reducir';
import { NO_SE_PUDO } from './CrearPerfil';
import { codigoDe, useMio } from './useMio';

const NO_ES_IMAGEN = 'No se pudo usar esa foto. Elige una JPG, PNG o WebP; el límite es 500 KB.';
const LLENAS = 'Ya tienes 3 fotos: quita una para poner otra.';

export function MiCorte() {
  const [corte, recargar] = useMio<Corte>('/mi/corte');
  if (corte.estado === 'cargando') return null;
  if (corte.estado === 'error') {
    return (
      <button type="button" className="boton w-full" onClick={recargar}>
        Reintentar «Mi corte»
      </button>
    );
  }
  return <Formulario inicial={corte.datos} />;
}

function Formulario({ inicial }: { inicial: Corte }) {
  const { auth } = useSesion();
  const [corte, setCorte] = useState(inicial);
  const [nota, setNota] = useState(inicial.nota);
  const [mostrar, setMostrar] = useState(inicial.mostrar);
  /** Cada aviso sale junto a lo que se tocó: en el celular la tarjeta no cabe entera. */
  const [aviso, setAviso] = useState('');
  const [guardado, setGuardado] = useState('');
  /** La que no se pudo subir: se conserva para reintentar. */
  const [pendiente, setPendiente] = useState<{ tipo: string; foto: Blob } | null>(null);
  const google = auth.fotoDeGoogle();

  async function hacer(
    accion: (token: string) => Promise<Corte>,
    avisar = setAviso,
    hecho = '',
  ) {
    setAviso('');
    setGuardado('');
    try {
      setCorte(await accion(await auth.token()));
      avisar(hecho);
      return true;
    } catch (error) {
      const codigo = codigoDe(error);
      avisar(
        codigo === 'fotos_llenas'
          ? LLENAS
          : codigo === 'imagen_no_valida'
            ? NO_ES_IMAGEN
            : NO_SE_PUDO,
      );
      return false;
    }
  }

  async function subir(tipo: string, foto: Blob) {
    const bien = await hacer((token) =>
      pedir<Corte>(`/mi/fotos/${tipo}`, token, { metodo: 'POST', cuerpo: foto }),
    );
    setPendiente(bien ? null : { tipo, foto });
  }

  async function elegida(tipo: string, imagen: ImageBitmap) {
    let foto: Blob;
    try {
      // Redibujarla quita la ubicación, la fecha y el equipo del archivo original.
      foto = await reducir(imagen);
    } catch {
      setAviso(NO_ES_IMAGEN);
      return;
    }
    await subir(tipo, foto);
  }

  async function usarGoogle(url: string) {
    try {
      // Con la dirección de la página, Google responde 429.
      const respuesta = await fetch(url, { referrerPolicy: 'no-referrer' });
      await elegida('perfil', await createImageBitmap(await respuesta.blob()));
    } catch {
      setAviso('No se pudo traer tu foto de Google.');
    }
  }

  const quitar = (id: string) =>
    void hacer((token) => pedir<Corte>(`/mi/fotos/${id}`, token, { metodo: 'DELETE' }));

  function guardar(evento: FormEvent) {
    evento.preventDefault();
    void hacer(
      (token) => pedir<Corte>('/mi/corte', token, { metodo: 'PUT', cuerpo: { nota, mostrar } }),
      setGuardado,
      'Guardado.',
    );
  }

  const sinSubir = () => setAviso(NO_ES_IMAGEN);
  const perfil = corte.perfil;

  return (
    <section className="space-y-3" aria-labelledby="mi-corte">
      <h2 id="mi-corte" className="text-2xl">
        Mi corte
      </h2>
      <div className="tarjeta space-y-4 p-4">
        <div className="flex flex-wrap items-center gap-3">
          {perfil && (
            <FotoPrivada
              key={perfil}
              ruta={`/mi/fotos/${perfil}`}
              alt="Tu foto de perfil"
              className="size-20 shrink-0 rounded-full"
            />
          )}
          <ElegirImagen
            texto={perfil ? 'Cambiar mi foto' : 'Poner mi foto'}
            elegida={(imagen) => void elegida('perfil', imagen)}
            ilegible={sinSubir}
          />
          {perfil ? (
            <button
              type="button"
              className="min-h-11 cursor-pointer text-suave underline"
              onClick={() => quitar(perfil)}
            >
              Quitar mi foto
            </button>
          ) : (
            google && (
              <button type="button" className="boton" onClick={() => void usarGoogle(google)}>
                Usar mi foto de Google
              </button>
            )
          )}
        </div>

        <p role="status" className="empty:hidden">
          {aviso}
        </p>

        <div className="space-y-2">
          <p className="text-suave">Hasta 3 fotos del corte que te gusta: tuyas o de referencia.</p>
          <ul className="grid grid-cols-3 gap-2 empty:hidden">
            {corte.fotos.map((id, i) => (
              <li key={id}>
                <FotoPrivada
                  ruta={`/mi/fotos/${id}`}
                  alt={`Foto ${i + 1} de tu corte`}
                  className="aspect-square w-full rounded-2xl"
                />
                <button
                  type="button"
                  aria-label={`Quitar foto ${i + 1}`}
                  className="grid min-h-11 w-full cursor-pointer place-items-center text-suave"
                  onClick={() => quitar(id)}
                >
                  <Trash2 aria-hidden size={18} />
                </button>
              </li>
            ))}
          </ul>
          {corte.fotos.length < 3 ? (
            <ElegirImagen
              texto="Agregar foto"
              elegida={(imagen) => void elegida('corte', imagen)}
              ilegible={sinSubir}
            />
          ) : (
            <p className="text-sm text-suave">{LLENAS}</p>
          )}
        </div>

        {pendiente && (
          <button
            type="button"
            className="boton w-full"
            onClick={() => void subir(pendiente.tipo, pendiente.foto)}
          >
            Reintentar la subida de tu foto
          </button>
        )}

        <form className="space-y-3" onSubmit={guardar}>
          <div className="space-y-1">
            <label className="block space-y-1 font-bold">
              <span>Cómo te gusta</span>
              <textarea
                className="campo block resize-y py-2.5"
                rows={3}
                maxLength={200}
                value={nota}
                onChange={(e) => setNota(e.target.value)}
              />
            </label>
            <p className="text-sm text-suave">No escribas datos de salud.</p>
          </div>
          <label className="flex min-h-11 cursor-pointer items-center justify-between gap-3">
            <span className="font-bold">Mostrar a mi barbería</span>
            <input
              type="checkbox"
              role="switch"
              className="interruptor"
              aria-describedby="quien-lo-ve"
              checked={mostrar}
              onChange={(e) => setMostrar(e.target.checked)}
            />
          </label>
          <p id="quien-lo-ve" className="text-sm text-suave">
            Tu foto y tu corte los ven el barbero de tu cita y el dueño, desde que reservas hasta
            que termina ese día.
          </p>
          <button type="submit" className="boton w-full">
            Guardar mi corte
          </button>
        </form>
        <p role="status" className="empty:hidden">
          {guardado}
        </p>
      </div>
    </section>
  );
}
