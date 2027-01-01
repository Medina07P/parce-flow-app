import { useState, type FormEvent } from 'react';
import { Link, Navigate, useNavigate } from 'react-router';
import type { Yo } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { useRecurso } from '../../api/useRecurso';
import { AvisoError, Cargando } from '../../componentes/Estados';
import { Mensaje } from '../../componentes/Mensaje';
import { useSesion } from '../../sesion/contexto';
import { Formulario } from '../acceso/Formulario';
import { Verificar } from '../acceso/Verificar';
import { enlaceDesde } from '../admin/formato';
import { Turnstile } from '../reserva/Turnstile';

/** El registro del dueño (spec 20). */
export function Crear() {
  const { usuario } = useSesion();
  if (usuario === undefined) return <Cargando />;
  if (!usuario) return <Formulario intro="Crea tu cuenta para abrir tu barbería." />;
  if (!usuario.verificado) return <Verificar />;
  return <SinBarberia />;
}

/** Quien ya tiene una barbería va a ella. */
function SinBarberia() {
  const [yo, reintentar] = useRecurso<Yo>('/yo');
  if (yo.estado === 'cargando') return <Cargando />;
  if (yo.estado === 'error') return <AvisoError codigo={yo.codigo} reintentar={reintentar} />;
  if (yo.datos.es_superadmin || yo.datos.barberias.length > 0) return <Navigate to="/" replace />;
  return <Datos />;
}

function Datos() {
  const ir = useNavigate();
  const { enviar, enviando, error } = useEnvio();
  const [nombre, setNombre] = useState('');
  const [enlace, setEnlace] = useState<string | null>(null);
  const [celular, setCelular] = useState('');
  const [corto, setCorto] = useState(false);
  const [barbero, setBarbero] = useState('');
  const [acepta, setAcepta] = useState(false);
  const [comprobante, setComprobante] = useState('');
  const [intento, setIntento] = useState(0);
  const slug = enlace ?? enlaceDesde(nombre);
  const malEnlace = error?.codigo === 'enlace_ocupado' || error?.campo === 'enlace';

  async function crear(evento: FormEvent) {
    evento.preventDefault();
    const creada = await enviar<{ slug: string }>(
      '/registro',
      {
        metodo: 'POST',
        cuerpo: {
          nombre,
          slug,
          celular,
          barbero: corto ? barbero : null,
          acepta,
          turnstile: comprobante,
        },
      },
      // El comprobante sirve una sola vez.
      () => setIntento((n) => n + 1),
    );
    if (creada) void ir(`/b/${creada.slug}/mas`);
  }

  return (
    <section className="space-y-4">
      <h1 className="text-3xl">Crea tu barbería</h1>
      <p className="text-suave">7 días gratis, sin pedir tarjeta.</p>
      <Link className="boton w-full" to="/mi">
        Soy cliente, ir a mi perfil
      </Link>
      <form className="space-y-4" onSubmit={(e) => void crear(e)}>
        <label className="block font-bold">
          Nombre de tu barbería
          <input
            className="campo mt-1"
            required
            maxLength={80}
            value={nombre}
            onChange={(e) => setNombre(e.target.value)}
          />
        </label>
        <div>
          <label className="block font-bold">
            Enlace de reservas
            <input
              className="campo mt-1 aria-invalid:border-peligro"
              required
              autoCapitalize="none"
              aria-invalid={malEnlace || undefined}
              aria-describedby="ayuda-enlace"
              value={slug}
              onChange={(e) => setEnlace(e.target.value)}
            />
          </label>
          <p id="ayuda-enlace" className="mt-1 text-sm break-all text-suave">
            parceflow.com/b/{slug || 'tu-barberia'}. Después no se puede cambiar.
          </p>
        </div>
        <label className="block font-bold">
          Tu celular
          <input
            className="campo mt-1"
            type="tel"
            inputMode="numeric"
            required
            value={celular}
            onChange={(e) => setCelular(e.target.value)}
          />
        </label>
        <label className="flex min-h-11 cursor-pointer items-center gap-3 font-bold">
          <input
            type="checkbox"
            className="size-6 shrink-0 accent-acento"
            checked={corto}
            onChange={(e) => setCorto(e.target.checked)}
          />
          Yo también corto
        </label>
        {corto && (
          <label className="block font-bold">
            Nombre que verán tus clientes
            <input
              className="campo mt-1"
              required
              maxLength={80}
              value={barbero}
              onChange={(e) => setBarbero(e.target.value)}
            />
          </label>
        )}
        <label className="flex min-h-11 cursor-pointer items-start gap-3">
          <input
            type="checkbox"
            className="mt-0.5 size-6 shrink-0 accent-acento"
            required
            checked={acepta}
            onChange={(e) => setAcepta(e.target.checked)}
          />
          <span>
            Acepto los{' '}
            <Link className="font-bold text-acento underline" to="/terminos" target="_blank">
              términos del servicio
            </Link>{' '}
            y la{' '}
            <Link className="font-bold text-acento underline" to="/privacidad" target="_blank">
              política de datos
            </Link>
          </span>
        </label>
        <Turnstile key={intento} alTener={setComprobante} />
        <Mensaje error={error} />
        <button type="submit" className="boton-principal w-full" disabled={enviando || !comprobante}>
          Crear y empezar la prueba
        </button>
      </form>
    </section>
  );
}
