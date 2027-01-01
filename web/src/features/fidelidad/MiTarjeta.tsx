import { Gift } from 'lucide-react';
import { descuento } from './textos';

/** El avance propio: en el enlace de una cita atendida y en «Mis barberías». */
export function MiTarjeta({
  avance,
}: {
  avance: { activo: boolean; sellos: number; cortes: number; premio?: number | null };
}) {
  if (!avance.activo && avance.premio == null) return null;
  return (
    <p className="flex items-center gap-2 font-bold">
      <Gift aria-hidden size={18} className="shrink-0" />
      {avance.premio != null
        ? `Tienes un premio: ${avance.premio === 100 ? 'un servicio gratis' : descuento(avance.premio)}`
        : `Llevas ${avance.sellos} de ${avance.cortes} visitas`}
    </p>
  );
}
