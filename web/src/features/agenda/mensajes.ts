import { enlaceCita } from '../../api/enlace';
import type { CitaAgenda, EnEsperaFila } from '../../api/tipos';
import { enlaceE164 } from '../../api/whatsapp';
import { premioEnPalabras } from '../fidelidad/textos';
import { hora12 } from '../horario/horas';
import { fechaLarga } from '../reserva/textos';
import { otroDia, yaEmpezo, type Reloj } from './textos';

/** Sin código (no ve el celular) el mensaje va sin enlace. */
const conEnlace = (texto: string, codigo: string | null | undefined) =>
  codigo ? `${texto}\n\nConfirma o cancela aquí: ${enlaceCita(codigo)}` : texto;

/**
 * El mensaje que toca según el estado de la cita (spec 07d, §5). Se abre escrito, sin enviar.
 * `reloj` solo sobra donde la cita ya está cancelada.
 */
export function mensaje(cita: CitaAgenda, barberia: string, reloj?: Reloj) {
  if (!cita.celular) return null;
  // Desde la hora de la cita ya no hay nada que confirmar ni recordar.
  if (cita.estado !== 'cancelada' && reloj && yaEmpezo(cita, reloj)) return null;
  const { nombre, servicio } = cita;
  const dia = fechaLarga(cita.fecha).toLowerCase();
  // «p. m.» ya trae el punto que cierra la frase.
  const hora = hora12(cita.hora);
  const partes = {
    reservada: [
      'Escribir para confirmar',
      `tu cita de ${servicio} quedó confirmada para el ${dia} a las ${hora}`,
    ],
    confirmada: [
      'Enviar recordatorio',
      `te recordamos tu cita de ${servicio} el ${dia} a las ${hora}`,
    ],
    cancelada: [
      'Avisar que se canceló',
      `tu cita de ${servicio} del ${dia} a las ${hora} quedó cancelada.`,
    ],
  } as Partial<Record<CitaAgenda['estado'], string[]>>;
  const parte = partes[cita.estado];
  if (!parte) return null;
  const [accion, frase] = parte;
  const texto = `Hola ${nombre}, ${frase} ${barberia}`;
  return {
    etiqueta: `${accion} por WhatsApp`,
    enlace: enlaceE164(
      cita.celular,
      cita.estado === 'cancelada' ? texto : conEnlace(texto, cita.codigo),
    ),
  };
}

/** El aviso de que la cita quedó en otro momento. */
export function mensajeCambio(cita: CitaAgenda, barberia: string, hoy: string) {
  if (!cita.celular) return null;
  const dia =
    cita.fecha === hoy
      ? 'hoy'
      : cita.fecha === otroDia(hoy, 1)
        ? 'mañana'
        : `el ${fechaLarga(cita.fecha).toLowerCase()}`;
  const texto = conEnlace(
    `Hola ${cita.nombre}, tu cita de ${cita.servicio} quedó para ${dia} a las ${hora12(cita.hora)} ${barberia}`,
    cita.codigo,
  );
  return { texto, enlace: enlaceE164(cita.celular, texto) };
}

/** Pide la calificación de una cita atendida (spec 12b). Sin celular o sin enlace, no hay mensaje. */
export function mensajeCalificacion(cita: CitaAgenda, barberia: string, barbero: string) {
  if (!cita.celular || !cita.codigo) return null;
  const texto = `Hola ${cita.nombre}, gracias por venir a ${barberia}. ¿Cómo te fue con ${barbero}? Califica aquí: ${enlaceCita(cita.codigo)}`;
  return { etiqueta: 'Pedir calificación', enlace: enlaceE164(cita.celular, texto) };
}

/** Avisa que completó la tarjeta (spec 17). El enlace muestra su avance. */
export function mensajePremio(cita: CitaAgenda, barberia: string, descuento: number) {
  if (!cita.celular) return null;
  const texto = `Hola ${cita.nombre}, completaste tu tarjeta en ${barberia}: tienes ${premioEnPalabras(descuento)} en tu próxima visita.`;
  const enlace = cita.codigo ? `\n\nMíralo aquí: ${enlaceCita(cita.codigo)}` : '';
  return enlaceE164(cita.celular, texto + enlace);
}

/** El cupo que se liberó (spec 31). Sin celular no hay mensaje. */
export function mensajeEspera(e: EnEsperaFila, barberia: string, fecha: string, slug: string) {
  if (!e.celular) return null;
  const dia = fechaLarga(fecha).toLowerCase();
  const enlace = `${window.location.origin}/b/${slug}`;
  return enlaceE164(
    e.celular,
    `Hola ${e.nombre}, te escribe ${barberia}. Se liberó un cupo el ${dia}. Resérvalo aquí: ${enlace}`,
  );
}
