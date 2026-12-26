import { ChevronLeft } from 'lucide-react';
import { useState, type FormEvent } from 'react';
import { Link, useNavigate } from 'react-router';
import type { DetalleBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { enlaceDesde, hoy, masDias } from './formato';
import { Mensaje } from '../../componentes/Mensaje';

export function Volver() {
  return (
    <Link to="/admin" className="inline-flex min-h-11 items-center gap-1 font-bold text-acento">
      <ChevronLeft aria-hidden size={18} />
      Barberías
    </Link>
  );
}

export function Nueva() {
  const ir = useNavigate();
  const { enviar, enviando, error } = useEnvio();
  const [nombre, setNombre] = useState('');
  const [enlace, setEnlace] = useState<string | null>(null);
  const [correo, setCorreo] = useState('');
  const [zona, setZona] = useState('America/Bogota');
  const [moneda, setMoneda] = useState('COP');
  const [pagaHasta, setPagaHasta] = useState(() => masDias(hoy(), 7));
  const slug = enlace ?? enlaceDesde(nombre);
  const malEnlace = error?.codigo === 'enlace_ocupado' || error?.campo === 'enlace';

  async function crear(evento: FormEvent) {
    evento.preventDefault();
    const creada = await enviar<DetalleBarberia>('/admin/barberias', {
      metodo: 'POST',
      cuerpo: {
        slug,
        nombre,
        correo_dueno: correo,
        zona_horaria: zona,
        moneda,
        paga_hasta: pagaHasta || null,
      },
    });
    if (creada) {
      void ir(`/admin/barberias/${creada.id}`, {
        state: { aviso: 'Barbería creada. Envía el enlace de invitación al dueño.' },
      });
    }
  }

  return (
    <section className="space-y-4">
      <Volver />
      <h1 className="text-3xl">Nueva barbería</h1>
      <form className="space-y-4" onSubmit={(e) => void crear(e)}>
        <label className="block font-bold">
          Nombre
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
          <p id="ayuda-enlace" className="mt-1 text-sm text-suave">
            <span className="block break-all">parceflow.com/b/{slug || '…'}</span>
            Después no se puede cambiar: los QR impresos dejarían de funcionar.
          </p>
        </div>
        <label className="block font-bold">
          Correo del dueño
          <input
            className="campo mt-1"
            type="email"
            required
            value={correo}
            onChange={(e) => setCorreo(e.target.value)}
          />
        </label>
        <label className="block font-bold">
          Zona horaria
          <select className="campo mt-1" value={zona} onChange={(e) => setZona(e.target.value)}>
            <option value="America/Bogota">Colombia (America/Bogota)</option>
            <option value="America/Mexico_City">México (America/Mexico_City)</option>
            <option value="America/Lima">Perú (America/Lima)</option>
          </select>
        </label>
        <label className="block font-bold">
          Moneda
          <select className="campo mt-1" value={moneda} onChange={(e) => setMoneda(e.target.value)}>
            <option value="COP">Peso colombiano (COP)</option>
            <option value="MXN">Peso mexicano (MXN)</option>
            <option value="PEN">Sol (PEN)</option>
          </select>
        </label>
        <div>
          <label className="block font-bold">
            Paga hasta
            <input
              className="campo mt-1"
              type="date"
              value={pagaHasta}
              onChange={(e) => setPagaHasta(e.target.value)}
            />
          </label>
          <p className="mt-1 text-sm text-suave">7 días de prueba. Luego hay 5 de gracia.</p>
        </div>
        <Mensaje error={error} />
        <button type="submit" className="boton-principal w-full" disabled={enviando}>
          Crear barbería
        </button>
      </form>
    </section>
  );
}
