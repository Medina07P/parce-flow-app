import { Ban, Link2, Phone, Star, WifiOff, BellRing } from 'lucide-react';
import { Link } from 'react-router';

const CORREO = 'hola@parceflow.com';
const PRUEBA = `mailto:${CORREO}?subject=${encodeURIComponent('Quiero probar parce-flow')}`;

/** Un día de ejemplo: cada barra usa un color de la marca. */
const DIA = [
  { hora: '9:00', servicio: 'Corte', barra: 'w-full bg-chiva-amarillo' },
  { hora: '9:30', servicio: 'Barba', barra: 'w-2/3 bg-[#6d8bff]' },
  { hora: '10:00', servicio: 'Corte y barba', barra: 'w-1/3 bg-chiva-rojo' },
];

const HACE = [
  {
    Icono: Link2,
    titulo: 'Tus clientes reservan solos',
    texto: 'Les compartes un enlace. Eligen barbero, servicio y hora, sin crear cuenta.',
  },
  {
    Icono: BellRing,
    titulo: 'El equipo se entera al instante',
    texto: 'La agenda se actualiza sola y el celular puede avisar cada cita nueva.',
  },
  {
    Icono: WifiOff,
    titulo: 'Aguanta sin señal',
    texto: 'Marcas asistencia y anotas citas; suben cuando vuelve la conexión.',
  },
  {
    Icono: Star,
    titulo: 'Cada barbero muestra su trabajo',
    texto: 'Perfil, fotos de cortes y calificaciones de quienes ya se sentaron en su silla.',
  },
];

export function Presentacion() {
  return (
    <div data-ancha className="space-y-14 pt-4">
      <div className="space-y-10 min-[900px]:grid min-[900px]:grid-cols-2 min-[900px]:items-center min-[900px]:gap-12 min-[900px]:space-y-0">
        <section className="space-y-5">
          <h1 className="text-5xl min-[900px]:text-7xl">Que te reserven solos, parce.</h1>
          <p className="text-lg text-suave">
            La agenda para tu barbería: los clientes piden su cita desde el celular y tú no
            contestas mensajes con las tijeras en la mano.
          </p>
          <div className="flex flex-wrap gap-3">
            <a className="boton-principal" href={PRUEBA}>
              Pide tu prueba
            </a>
            <Link className="boton" to="/entrar">
              Entrar
            </Link>
          </div>
          <p className="text-sm text-suave">
            ¿Vas a pedir un corte? Usa el enlace que te dio tu barbería.
          </p>
          <Link className="-mt-4 flex min-h-11 items-center text-sm font-bold text-acento underline" to="/mi">
            Mi cuenta de cliente
          </Link>
        </section>

        <figure className="space-y-2">
          <ul className="space-y-2">
            {DIA.map(({ hora, servicio, barra }) => (
              <li key={hora} className="tarjeta flex items-center gap-4 p-4">
                <span className="w-14 font-titulo text-xl font-extrabold tabular-nums">{hora}</span>
                <span className="min-w-0 flex-1 space-y-2">
                  <span className="block font-bold">{servicio}</span>
                  <span aria-hidden className={`block h-1.5 rounded-full ${barra}`} />
                </span>
              </li>
            ))}
            <li className="flex items-center gap-4 rounded-[1.375rem] border-2 border-dashed border-borde p-4 text-suave">
              <span className="w-14 font-titulo text-xl font-extrabold tabular-nums line-through">
                10:00
              </span>
              <span className="flex min-w-0 flex-1 items-center gap-2">
                <Ban aria-hidden size={18} className="shrink-0" />
                Ya está tomada: no se puede reservar dos veces.
              </span>
            </li>
          </ul>
          <figcaption className="text-center text-sm text-suave">
            Ejemplo del día de un barbero.
          </figcaption>
        </figure>
      </div>

      <section className="space-y-6">
        <h2 className="text-3xl">Lo que hace por tu barbería</h2>
        <ul className="grid gap-x-12 gap-y-7 min-[900px]:grid-cols-2">
          {HACE.map(({ Icono, titulo, texto }) => (
            <li key={titulo} className="flex gap-4">
              <span className="grid size-12 shrink-0 place-items-center rounded-2xl bg-icono-fondo">
                <Icono aria-hidden size={22} />
              </span>
              <span>
                <span className="block font-titulo text-lg font-extrabold">{titulo}</span>
                <span className="block text-suave">{texto}</span>
              </span>
            </li>
          ))}
        </ul>
      </section>

      <section className="space-y-4 rounded-[1.375rem] bg-relleno p-6 text-sobre-relleno">
        <h2 className="text-3xl">Un solo precio</h2>
        <p>
          <span className="font-titulo text-5xl font-extrabold">$ 40.000</span> al mes por
          barbería.
        </p>
        <p>
          Los primeros 7 días son gratis. Sin permanencia, sin cobros automáticos y sin pedir tu
          tarjeta.
        </p>
        <p className="flex items-center gap-2">
          <Phone aria-hidden size={18} />
          <a className="min-h-11 py-2.5 font-bold underline" href="tel:+573014518350">
            301 451 8350
          </a>
        </p>
      </section>

      <footer className="flex flex-wrap gap-x-5 text-sm text-suave">
        <Link className="py-3 underline" to="/terminos">
          Términos del servicio
        </Link>
        <Link className="py-3 underline" to="/privacidad">
          Política de datos
        </Link>
        <a
          className="py-3 underline"
          href="https://www.sic.gov.co"
          target="_blank"
          rel="noopener noreferrer"
        >
          Superintendencia de Industria y Comercio
        </a>
      </footer>
    </div>
  );
}
