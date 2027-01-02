import { CircleAlert } from 'lucide-react';
import type { ErrorApi } from '../api/cliente';

const CAMPOS: Record<string, string> = {
  celular_dueno: 'Revisa tu celular: 10 dígitos, empieza por 3.',
  nombre_barbero: 'Escribe el nombre que verán tus clientes.',
  terminos: 'Marca la casilla para continuar.',
  enlace:
    'El enlace debe tener de 3 a 40 minúsculas, números o guiones, y no ser una palabra reservada.',
  descripcion_local: 'La descripción admite hasta 200 caracteres.',
  direccion: 'La dirección admite hasta 120 caracteres.',
  mapa: 'Pega el enlace de Google Maps o Waze, empezando por https://',
  paleta: 'Elige uno de los colores de la lista.',
  fondo: 'Ese color no sirve. Elige otro.',
  estrellas: 'Elige de 1 a 5 estrellas.',
  comentario: 'El comentario admite hasta 280 caracteres.',
  nombre: 'Escribe un nombre de hasta 80 caracteres.',
  apellido: 'Escribe tu apellido.',
  celular: 'Revisa el celular: 10 dígitos, o con + si es de otro país.',
  hora: 'Revisa la hora: va de 5 en 5 minutos.',
  nota: 'La nota admite hasta 200 caracteres.',
  autorizacion: 'Marca la autorización para poder reservar.',
  servicio: 'Ese servicio ya no está disponible. Recarga la página.',
  barbero: 'Ese barbero ya no está disponible. Recarga la página.',
  correo: 'Ese correo no es válido o ya lo usa otra persona.',
  zona_horaria: 'Elige una zona horaria.',
  moneda: 'Elige una moneda.',
  fecha: 'Revisa la fecha del pago.',
  valor: 'Escribe el valor en números, sin decimales.',
  medio: 'Elige el medio de pago.',
  paga_hasta: 'Revisa la fecha de «paga hasta».',
  duracion: 'La duración va de 5 a 480 minutos, de 5 en 5.',
  precio: 'Escribe el precio en números, sin decimales.',
  color: 'Elige un color.',
  servicios: 'Revisa los servicios: alguno ya no existe.',
  descuento: 'El descuento va de 1 a 100.',
  cumple: 'Revisa el día y el mes de tu cumpleaños.',
  texto: 'El texto admite hasta 80 caracteres.',
  descripcion: 'La descripción admite hasta 160 caracteres.',
  especialidades: 'Hasta 6 especialidades, de máximo 24 caracteres.',
  instagram: 'Pega la dirección completa de Instagram, empezando por https://',
  tiktok: 'Pega la dirección completa de TikTok, empezando por https://',
  youtube: 'Pega la dirección completa de YouTube, empezando por https://',
  facebook: 'Pega la dirección completa de Facebook, empezando por https://',
  whatsapp: 'El número está incompleto. Escribe al menos 10 dígitos.',
  intervalo: 'El intervalo va de 10 a 120 minutos.',
  plazo: 'El plazo va de 0 a 48 horas.',
  anticipacion: 'La anticipación va de 0 minutos a 1 día.',
  soy_yo: 'Ya tienes tu ficha de barbero.',
  fechas:
    'Revisa las fechas: la final no puede ser antes de la inicial y una solicitud empieza desde hoy.',
  horas: 'La hora final debe ser después de la inicial.',
  motivo: 'El motivo admite hasta 200 caracteres.',
  respuesta: 'La respuesta admite hasta 200 caracteres.',
  barbero_id: 'Elige para quién es el permiso.',
  horario:
    'Revisa las horas: la salida va después de la entrada y el descanso queda dentro del turno.',
};

const CODIGOS: Record<string, string> = {
  prueba_usada: 'Ese correo o ese celular ya usaron la prueba. Escríbenos al 301 451 8350.',
  enlace_no_valido:
    'Pega un enlace que empiece por https://. De YouTube, TikTok, Instagram, Facebook o Drive, el de un video o archivo, no el de un perfil o una carpeta.',
  portafolio_lleno: 'Tienes las 30 publicaciones. Quita una para subir otra.',
  permiso_de_imagen_requerido:
    'Confirma el permiso de las personas que aparecen para poder publicar.',
  enlace_ocupado: 'Ese enlace ya está ocupado. Prueba con otro.',
  imagen_no_valida:
    'Ese archivo no es una imagen que podamos usar. Elige una foto JPG, PNG o WebP.',
  permiso_ya_respondido: 'Este permiso ya fue respondido. Vuelve a Permisos para ver cómo quedó.',
  sin_verificar: 'Espera un momento a que termine la verificación.',
  verificacion_fallida: 'No pudimos comprobar que eres una persona. Intenta de nuevo.',
  demasiadas_peticiones: 'Hiciste muchos intentos. Espera unos minutos.',
  ultimo_dueno: 'Es el único dueño. Agrega otro antes de quitarlo.',
  sin_conexion: 'Sin conexión. Revisa tu internet y vuelve a intentarlo.',
  sin_permiso: 'No tienes permiso para hacer esto.',
  cita_cambio: 'Esta cita ya cambió. Revisa cómo quedó.',
  nota_cambio:
    'Alguien cambió la nota mientras escribías. Esta es la nueva; vuelve a hacer tu cambio.',
  cliente_con_citas: 'Tiene citas por venir. Cancélalas o espera a que pasen.',
  cita_pagada:
    'Esta cita ya se le pagó al barbero. Para cambiarla hay que anular el pago en la caja.',
  saldo_cambio: 'El saldo cambió. Revisa cómo quedó.',
  hay_cupo: 'Se liberó una hora. Elígela arriba.',
  limite_de_espera: 'Ya estás en espera en 3 días. Escríbele a la barbería.',
  franja_ocupada: 'Esa hora ya está ocupada. Mueve primero la otra cita.',
};

export function Mensaje({ error, id }: { error: ErrorApi | null; id?: string }) {
  if (!error) return null;
  const texto =
    error.codigo === 'celular_repetido'
      ? `Ese celular ya es de ${error.de}.`
      : ((error.campo && CAMPOS[error.campo]) ??
        CODIGOS[error.codigo] ??
        'No se pudo guardar. Intenta de nuevo en un momento.');
  return (
    <p id={id} role="alert" className="flex gap-2 font-medium text-peligro">
      <CircleAlert aria-hidden size={18} className="mt-1 shrink-0" />
      {texto}
    </p>
  );
}
