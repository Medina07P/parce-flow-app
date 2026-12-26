import { Copy, Download } from 'lucide-react';
import qrcode from 'qrcode-generator';
import { useState } from 'react';
import { Hecho } from '../../componentes/Hecho';

/** Módulos en blanco alrededor, para que la cámara lo lea. */
const MARGEN = 4;
const PIXELES = 1024;

function modulos(texto: string) {
  const qr = qrcode(0, 'M');
  qr.addData(texto);
  qr.make();
  const lado = qr.getModuleCount();
  const oscuros: [number, number][] = [];
  for (let y = 0; y < lado; y++) {
    for (let x = 0; x < lado; x++) if (qr.isDark(y, x)) oscuros.push([x + MARGEN, y + MARGEN]);
  }
  return { lado: lado + 2 * MARGEN, oscuros };
}

function descargar({ lado, oscuros }: ReturnType<typeof modulos>, nombre: string) {
  const lienzo = document.createElement('canvas');
  const paso = Math.floor(PIXELES / lado);
  lienzo.width = lienzo.height = paso * lado;
  const dibujo = lienzo.getContext('2d');
  if (!dibujo) return;
  dibujo.fillStyle = '#ffffff';
  dibujo.fillRect(0, 0, lienzo.width, lienzo.height);
  dibujo.fillStyle = '#000000';
  for (const [x, y] of oscuros) dibujo.fillRect(x * paso, y * paso, paso, paso);
  const enlace = document.createElement('a');
  enlace.href = lienzo.toDataURL('image/png');
  enlace.download = nombre;
  enlace.click();
}

/** El enlace y el QR con los que los clientes llegan a reservar. */
export function PaginaDeReservas({ slug }: { slug: string }) {
  const enlace = `${window.location.origin}/b/${slug}`;
  const [aviso, setAviso] = useState('');
  const qr = modulos(enlace);

  async function copiar() {
    try {
      await navigator.clipboard.writeText(enlace);
      setAviso('Enlace copiado.');
    } catch {
      setAviso('Copia el enlace a mano.');
    }
  }

  return (
    <section className="space-y-3 border-t-2 border-borde pt-5">
      <h2 className="text-xl">Tu página de reservas</h2>
      <p className="text-suave">Compártela con tus clientes o pega el código QR en el local.</p>
      <p className="rounded-2xl border-2 border-borde bg-superficie p-3 break-all select-all">
        {enlace}
      </p>
      <button type="button" className="boton w-full" onClick={() => void copiar()}>
        <Copy aria-hidden size={18} />
        Copiar enlace
      </button>
      <Hecho aviso={aviso} />
      {/* Siempre negro sobre blanco: en tema oscuro las cámaras no lo leen invertido. */}
      <svg
        role="img"
        aria-label="Código QR de la página de reservas"
        viewBox={`0 0 ${qr.lado} ${qr.lado}`}
        shapeRendering="crispEdges"
        className="mx-auto size-48 rounded-2xl border-2 border-borde bg-white"
      >
        <path fill="#000" d={qr.oscuros.map(([x, y]) => `M${x} ${y}h1v1h-1z`).join('')} />
      </svg>
      <button
        type="button"
        className="boton w-full"
        onClick={() => descargar(qr, `qr-${slug}.png`)}
      >
        <Download aria-hidden size={18} />
        Descargar QR
      </button>
    </section>
  );
}
