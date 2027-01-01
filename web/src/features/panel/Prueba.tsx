import { useState } from 'react';
import type { PanelBarberia } from '../../api/tipos';
import { useEnvio } from '../../api/useEnvio';
import { Mensaje } from '../../componentes/Mensaje';

const WHATSAPP = '573014518350';

function titulo({ en_prueba, estado, dias_prueba }: PanelBarberia) {
  if (estado === 'vencida') {
    const que = en_prueba ? 'Tu prueba terminó' : 'Tu plan venció';
    return `${que}: tus clientes no pueden reservar`;
  }
  if (estado === 'en_gracia') return 'Tu plan venció. Págalo para no perder las reservas';
  if (!en_prueba || !dias_prueba) return null;
  if (dias_prueba === 1) return 'Hoy es tu último día de prueba';
  if (dias_prueba === 2) return 'Mañana termina tu prueba';
  return `Te quedan ${dias_prueba} días de prueba`;
}

/** La prueba o el plan vencido, con la forma de pasar a premium (spec 20 §5). */
export function Prueba({ barberia }: { barberia: PanelBarberia }) {
  const { enviar, error } = useEnvio();
  const [pedido, setPedido] = useState(barberia.pidio_premium);
  const texto = titulo(barberia);
  if (!texto) return null;
  const mensaje = `Hola, quiero el plan premium para ${barberia.nombre} (parceflow.com/b/${barberia.slug}).`;

  // Desde el penúltimo día la tarjeta se marca.
  const urge = barberia.en_prueba && (barberia.dias_prueba ?? 3) <= 2;

  return (
    <div className={`tarjeta space-y-2 p-4 ${urge ? 'border-2 border-acento' : ''}`}>
      <p className="font-titulo text-lg font-extrabold">{texto}</p>
      <p className="text-sm text-suave">Premium: $ 40.000 al mes por barbería.</p>
      {pedido && <p role="status">Recibimos tu solicitud. Te escribimos para el pago.</p>}
      <a
        className="boton-principal w-full"
        href={`https://wa.me/${WHATSAPP}?text=${encodeURIComponent(mensaje)}`}
        target="_blank"
        rel="noopener noreferrer"
        onClick={() =>
          void enviar(`/barberias/${barberia.id}/premium`, { metodo: 'POST' }).then(
            (respuesta) => respuesta !== null && setPedido(true),
          )
        }
      >
        Pedir premium
      </a>
      <Mensaje error={error} />
    </div>
  );
}
