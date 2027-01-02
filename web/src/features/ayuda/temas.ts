/** El manual (spec 32). Al cambiar una pantalla, revisa aquí su respuesta. */
export type Publico = 'dueno' | 'barbero' | 'cliente';

export interface Respuesta {
  id: string;
  pregunta: string;
  pasos: string[];
}

export interface Tema {
  titulo: string;
  respuestas: Respuesta[];
}

const r = (id: string, pregunta: string, ...pasos: string[]): Respuesta => ({
  id,
  pregunta,
  pasos,
});
const t = (titulo: string, ...respuestas: Respuesta[]): Tema => ({ titulo, respuestas });

// Lo que sirve igual al dueño y al barbero.
const anotarCita = r(
  'anotar-una-cita',
  '¿Cómo anoto una cita?',
  'En «Agenda», toca el botón «+», o «Agendar» en un hueco libre.',
  'Elige el servicio, el barbero, el día y la hora.',
  'Escribe el nombre. Si pones el celular, marca que el cliente autoriza guardar sus datos.',
  'Toca «Agendar cita».',
);
const cambiarCita = r(
  'cambiar-o-cancelar-una-cita',
  '¿Cómo cambio o cancelo una cita?',
  'En «Agenda», toca la cita.',
  'Para moverla, toca «Reprogramar», cambia lo que necesites y toca «Guardar cambio».',
  'Para cancelarla, toca «Cancelar la cita» y confirma.',
  'Si la cita tiene celular, después puedes avisarle por WhatsApp.',
);
const asistencia = r(
  'marcar-si-vino',
  '¿Cómo marco si el cliente vino?',
  'En «Agenda», toca la cita cuando ya haya llegado su hora.',
  'Toca «Atendida» o «No asistió».',
  'Si te equivocaste, el mismo día puedes tocar «Deshacer».',
);
const sinConexion = r(
  'sin-internet',
  '¿Qué pasa si no hay internet?',
  'La agenda guardada de la semana se sigue viendo.',
  'Las citas nuevas y la asistencia que marques quedan en el celular, con «Por subir».',
  'Suben solas al volver la señal. No cierres sesión antes: se perderían.',
  'Si algo no se pudo guardar, arriba de la agenda sale «No se guardó»: ahí lo descartas o, si es una cita nueva, eliges otra hora.',
);
const instalarEquipo = r(
  'instalar-la-app',
  '¿Cómo instalo la app en el celular?',
  'Toca «Instalar la app».',
  'En Android, confirma en el cuadro del navegador.',
  'En iPhone, abre la página en Safari, toca Compartir y elige «Agregar a inicio».',
);
const avisosEquipo = r(
  'avisos-de-reservas',
  '¿Cómo recibo un aviso cuando reservan?',
  'Entra a «Más».',
  'Enciende «Avisarme de las reservas» y permite las notificaciones.',
  'En iPhone, primero instala la app y actívalo desde el icono.',
);
const entrar = r(
  'entrar-a-mi-cuenta',
  '¿Cómo entro o recupero mi contraseña?',
  'En la página de entrada, usa «Continuar con Google» o tu correo y contraseña.',
  'Si creas la cuenta con correo, verifica el enlace que te llega.',
  'Si olvidaste la contraseña, toca «Recuperar contraseña».',
);

const DUENO: Tema[] = [
  t(
    'Primeros pasos',
    r(
      'empezar',
      '¿Por dónde empiezo?',
      'Crea tus servicios, con precio y duración.',
      'Crea tus barberos y marca qué servicios hace cada uno. Si tú cortas, créate tu ficha.',
      'Pon el horario de cada barbero. Sin horario no recibe reservas.',
      'Copia tu enlace de reservas en «Más», «Ajustes», y compártelo.',
    ),
    entrar,
  ),
  t(
    'Servicios y horarios',
    r(
      'crear-un-servicio',
      '¿Cómo creo o cambio un servicio?',
      'Entra a «Más», «Servicios».',
      'Toca «Nuevo servicio», o el servicio que quieres cambiar.',
      'Pon el nombre, el precio y la duración, y guarda.',
      'Si dejas de ofrecerlo, toca «Desactivar servicio»: no se borra.',
    ),
    r(
      'poner-el-horario',
      '¿Cómo pongo el horario de un barbero?',
      'Entra a «Más», «Barberos», y toca el barbero.',
      'Toca «Horario». La primera vez puedes empezar con una semana ya armada.',
      'Toca un día para cambiar la entrada, la salida o el descanso, y toca «Guardar día».',
    ),
  ),
  t(
    'Barberos y permisos',
    r(
      'agregar-un-barbero',
      '¿Cómo agrego un barbero y le doy acceso?',
      'En «Más», «Barberos», toca «Nuevo barbero» y créalo. No necesita cuenta para recibir reservas.',
      'Para que entre desde su celular, abre su ficha y toca «Dar acceso» con su correo.',
      'Toca «Copiar enlace» y envíaselo. Debe entrar con ese mismo correo.',
      'En su ficha eliges si puede confirmar, ver celulares y agendar.',
    ),
    r(
      'registrar-un-permiso',
      '¿Cómo anoto un festivo, unas vacaciones o una salida?',
      'Entra a «Más», «Permisos», y toca «Registrar permiso».',
      'Elige para quién es (o «Toda la barbería») y cuánto tiempo.',
      'Los que pida un barbero salen en «Por responder».',
      'Aprobar no cancela citas: toca «Ver citas afectadas» para pasarlas a otro barbero o cancelarlas.',
    ),
  ),
  t(
    'Agenda',
    anotarCita,
    cambiarCita,
    asistencia,
    r(
      'confirmar-solicitudes',
      '¿Cómo confirmo las reservas que llegan?',
      'Solo hace falta si en «Ajustes» apagaste «Confirmar reservas sola».',
      'Entra a «Solicitudes» y toca «Confirmar» o «Cancelar».',
    ),
  ),
  t(
    'Clientes',
    r(
      'fichas-de-clientes',
      '¿Dónde están mis clientes y cómo corrijo sus datos?',
      'Entra a «Más», «Clientes», y busca por nombre o celular.',
      'En la ficha ves sus visitas, y puedes anotar sus gustos o escribirle.',
      'Para corregir nombre o celular, toca «Editar».',
      'Si pide que borres sus datos, toca «Anonimizar cliente». No se puede deshacer.',
    ),
    r(
      'descargar-clientes',
      '¿Cómo descargo la lista de clientes?',
      'En «Más», «Clientes», toca «Descargar lista».',
      'El archivo tiene datos personales: guárdalo bien y no lo compartas.',
    ),
    r(
      'calificaciones',
      '¿Cómo pido y reviso las calificaciones?',
      'En «Agenda», abre una cita atendida y toca «Pedir calificación».',
      'Si la cita no tiene celular, toca «Copiar enlace para calificar» y envíaselo.',
      'Las ves en «Más», «Calificaciones».',
      '«Ocultar comentario» lo quita de tu página; las estrellas siguen contando.',
    ),
  ),
  t(
    'Caja',
    r(
      'encender-caja',
      '¿Cómo uso la caja y las comisiones?',
      'Entra a «Más», «Caja», y toca «Ajustes».',
      'Enciende «Usar la caja» y pon el porcentaje de cada barbero.',
      'Al marcar una cita como atendida, anota cómo pagó en «¿Cómo pagó?».',
    ),
    r(
      'pagar-a-un-barbero',
      '¿Cómo anoto un vale o un gasto y le pago a un barbero?',
      'En «Más», «Caja», toca «Vale» o «Gasto».',
      'Para pagar, toca «Pagar» junto al barbero, revisa las comisiones y vales, y toca «Confirmar pago».',
      'Un pago mal hecho se anula desde «Movimientos».',
    ),
  ),
  t(
    'Fidelidad y cumpleaños',
    r(
      'programa-de-fidelidad',
      '¿Cómo premio a quien vuelve o cumple años?',
      'Entra a «Más», «Fidelidad».',
      'Enciende el programa, elige cuántos cortes, el premio y los servicios que participan.',
      'Si quieres, agrega la cortesía de cumpleaños. Toca «Guardar programa».',
      'El premio se aplica desde la cita, en «Agenda».',
    ),
  ),
  t(
    'Mi página y enlace',
    r(
      'mi-pagina',
      '¿Cómo cambio lo que ve el cliente?',
      'Entra a «Más», «Mi página».',
      'Sube el logo y la portada, elige los colores y escribe la descripción y la dirección.',
      'Toca «Guardar página».',
    ),
    r(
      'compartir-el-enlace',
      '¿Cómo comparto mi enlace de reservas?',
      'En «Más», «Ajustes», toca «Copiar enlace», o «Descargar QR» para pegarlo en el local.',
      'En «Más», «Mi página», puedes enviarlo por WhatsApp, copiar el texto para Instagram y ver cómo ponerlo en Google.',
    ),
  ),
  t(
    'Reportes',
    r(
      'ver-ingresos',
      '¿Cuánto ha entrado esta semana o este mes?',
      'Entra a «Más», «Reportes».',
      'Elige «Semana» o «Mes», y cambia de período con las flechas.',
      'Cada cifra se compara con el período anterior.',
    ),
  ),
  t(
    'Lista de espera',
    r(
      'lista-de-espera',
      '¿Qué es «En espera»?',
      'Cuando un día está lleno, el cliente puede pedir que le avisen si se libera.',
      'En «Agenda», debajo de las citas de ese día, aparece «En espera».',
      'Si se libera un cupo, toca «WhatsApp» para escribirle. La hora no queda apartada: agéndala como cualquier cita.',
      'Toca «Quitar» cuando ya no haga falta. La lista se borra al pasar el día.',
    ),
  ),
  t(
    'Avisos',
    avisosEquipo,
    r(
      'invitar-a-volver',
      '¿Cómo invito a volver a un cliente?',
      'Entra a «Más», «Por invitar»: salen quienes aceptaron que se les recuerde y ya les toca.',
      'Toca «Escribir», en el horario permitido que muestra la pantalla.',
      'Si alguien pide que no le escribas, toca «Quitar recordatorios».',
    ),
  ),
  t('Sin conexión', sinConexion),
  t('Instalar', instalarEquipo),
  t(
    'Prueba y plan',
    r(
      'prueba-y-plan',
      '¿Cuánto dura la prueba y cómo pago?',
      'La prueba dura 7 días, sin pedir tarjeta.',
      'En «Más» ves los días que quedan y el precio.',
      'Toca «Pedir premium»: te escribimos para el pago.',
      'Si la barbería queda suspendida, escríbenos para reactivarla.',
    ),
  ),
];

const BARBERO: Tema[] = [
  t(
    'Agenda',
    anotarCita,
    cambiarCita,
    asistencia,
    r(
      'lo-que-puedo-hacer',
      '¿Por qué no veo el botón para agendar o confirmar?',
      'El dueño decide qué puede hacer cada barbero: confirmar, ver celulares y agendar.',
      'Pídele que lo active en tu ficha.',
    ),
  ),
  t(
    'Citas y clientes',
    r(
      'gustos-del-cliente',
      '¿Cómo veo cómo le gusta el corte a un cliente?',
      'En «Agenda», toca la cita.',
      'Ahí están sus gustos y, si el cliente la comparte, la foto de su corte.',
      'Toca «Anotar gustos» o «Editar nota». No anotes datos de salud.',
    ),
  ),
  t(
    'Horario',
    r(
      'mi-horario',
      '¿Dónde veo mi horario?',
      'Entra a «Más», «Mi horario».',
      'Lo cambia el dueño. Para faltar un día, pide un permiso.',
    ),
    entrar,
  ),
  t(
    'Permisos',
    r(
      'pedir-un-permiso',
      '¿Cómo pido un permiso?',
      'Entra a «Más», «Mis permisos», y toca «Pedir permiso».',
      'Elige los días o las horas y toca «Enviar solicitud».',
      'Mientras no lo aprueben, sigues recibiendo reservas. La respuesta sale ahí mismo.',
    ),
  ),
  t(
    'Mi caja',
    r(
      'mi-caja',
      '¿Cuánto me deben?',
      'Entra a «Más», «Mi caja». Aparece si la barbería usa la caja.',
      'Ves tus comisiones, tus vales y los últimos pagos.',
      'En «Mis ingresos» ves tu semana y tu mes.',
    ),
  ),
  t(
    'Perfil y portafolio',
    r(
      'mi-perfil',
      '¿Cómo pongo mi foto y mis trabajos?',
      'Entra a «Más», «Mi perfil».',
      'Sube tu foto, marca tus especialidades, agrega tus redes y toca «Guardar perfil».',
      'En «Portafolio» sube fotos, o pega el enlace de un video de YouTube, TikTok, Instagram, Facebook o de un archivo de Drive compartido con «cualquiera con el enlace». Publica solo con permiso de quien aparece.',
    ),
  ),
  t('Avisos', avisosEquipo),
  t('Sin conexión', sinConexion),
  t('Instalar', instalarEquipo),
];

const CLIENTE: Tema[] = [
  t(
    'Reservar',
    r(
      'reservar',
      '¿Cómo reservo?',
      'Abre el enlace de tu barbería.',
      'Elige hasta 4 servicios, el barbero, el día y la hora.',
      'Escribe tus datos, autoriza su uso y toca «Confirmar reserva».',
      'Guarda el enlace de tu cita: con él la cambias o la cancelas.',
    ),
  ),
  t(
    'Cambiar o cancelar',
    r(
      'cambiar-mi-cita',
      '¿Cómo cambio o cancelo mi cita?',
      'Abre el enlace de tu cita.',
      'Toca «Cambiar hora» o «Cancelar mi cita».',
      'Hay un plazo que pone la barbería. Si ya pasó, escríbele.',
    ),
  ),
  t(
    'Lista de espera',
    r(
      'avisenme-si-se-libera',
      'El día está lleno, ¿qué hago?',
      'Elige ese día y toca «Avísenme si se libera».',
      'Deja tu nombre y celular.',
      'La barbería te escribirá si hay cupo. No es una reserva ni está garantizado.',
    ),
  ),
  t(
    'Avisos',
    r(
      'recordatorio-de-mi-cita',
      '¿Cómo me recuerdan la cita?',
      'Abre el enlace de tu cita.',
      'Toca «Avisarme antes de mi cita» y permite las notificaciones.',
      'Si la barbería lo ofrece, marca también «Avísame cuando me toque volver».',
      'En iPhone, primero agrega la página a la pantalla de inicio.',
    ),
  ),
  t(
    'Mi cuenta',
    r(
      'mi-cuenta',
      '¿Para qué sirve la cuenta?',
      'Guarda tus citas y tus barberías. Es opcional.',
      'Al reservar, o desde el enlace de tu cita, toca «Guardar en mi perfil».',
      'En «Mi perfil» puedes dejar fotos de tu corte y tu cumpleaños.',
      'Ahí mismo puedes eliminar la cuenta.',
    ),
  ),
  t(
    'Premios',
    r(
      'mis-premios',
      '¿Cómo funcionan los premios?',
      'No todas las barberías tienen programa: si lo hay, se anuncia al reservar.',
      'Ves cuántas visitas llevas en el enlace de tu cita y en «Mi perfil».',
      'El premio lo aplica la barbería cuando te atiende.',
    ),
  ),
  t(
    'Instalar',
    r(
      'instalar-la-barberia',
      '¿Puedo dejar la barbería en mi pantalla de inicio?',
      'Abre la página de la barbería y, en el aviso de arriba, toca «Instalar».',
      'En iPhone, en Safari, toca Compartir y elige «Agregar a inicio».',
    ),
  ),
  t(
    'Registrar una barbería',
    r(
      'registrar-mi-barberia',
      '¿Cómo registro mi barbería?',
      'Entra a parceflow.com y toca «Crea tu barbería gratis». Si ya tienes sesión, «Crear mi barbería».',
      'Escribe el nombre, tu enlace de reservas y tu celular.',
      'Tienes 7 días gratis, sin pedir tarjeta.',
    ),
  ),
];

export const TEMAS: Record<Publico, Tema[]> = { dueno: DUENO, barbero: BARBERO, cliente: CLIENTE };

export const porId = (id: string) =>
  Object.values(TEMAS)
    .flatMap((temas) => temas.flatMap((tema) => tema.respuestas))
    .find((respuesta) => respuesta.id === id);
