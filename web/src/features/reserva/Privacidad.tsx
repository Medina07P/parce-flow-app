import { Contacto, Lista, Seccion } from '../legal/partes';

// La misma versión que la API guarda con cada autorización (AUTORIZACION_VERSION).
const VERSION = '2027-01-02';

export function Privacidad() {
  return (
    <main className="mx-auto max-w-md space-y-6 p-4">
      <header className="space-y-2">
        <h1 className="text-3xl">Política de tratamiento de datos</h1>
        <p className="text-sm text-suave">
          Versión {VERSION}. Rige desde el 2 de enero de 2027.
        </p>
        <p>
          parce-flow es un servicio para reservar citas en barberías. Aquí se explica qué datos
          personales se guardan, para qué y cómo pedir cambios, según la Ley 1581 de 2012 y el
          Decreto 1074 de 2015.
        </p>
      </header>

      <Seccion titulo="Quién responde por tus datos">
        <p>
          <b>Si reservas una cita,</b> responde la barbería donde reservas. parce-flow guarda los
          datos por encargo suyo y no los usa para nada propio.
        </p>
        <p>
          <b>Si tienes una cuenta como dueño o barbero,</b> responde parce-flow.
        </p>
        <p>
          <b>Si creas una cuenta de cliente,</b> parce-flow responde por los datos de la cuenta;
          cada barbería sigue respondiendo por tus citas.
        </p>
      </Seccion>

      <Seccion titulo="Contacto">
        <p>Para consultas, reclamos o solicitudes sobre tus datos:</p>
        <Contacto />
      </Seccion>

      <Seccion titulo="Qué datos se guardan y para qué">
        <Lista>
          <li>
            <b>De quien reserva:</b> nombre, apellido, celular, la nota que escriba y sus citas,
            para agendar, atenderle y contactarle sobre ellas; y, si lo anota, el día y el mes de su
            cumpleaños (sin el año), para darle la cortesía de la barbería.
          </li>
          <li>
            <b>Si te anotas en la lista de espera:</b> nombre, celular, el servicio, el barbero y el
            día, para que la barbería te escriba si se libera un cupo. Se borra al pasar ese día.
          </li>
          <li>
            <b>Si autorizas que te recuerden volver:</b> se calcula cada cuánto vas a partir de tus
            citas en esa barbería, o se usa la frecuencia que elijas, para avisarte por
            notificación o WhatsApp. Puedes apagarlo cuando quieras en el enlace de tu cita.
          </li>
          <li>
            <b>De tu cuenta de cliente:</b> nombre, correo, celular si lo pones y las citas que
            guardes y tus barberías favoritas, para mostrarte tu historial. Si quieres, también tu foto,
            hasta 3 fotos de cómo te gusta el corte y una nota. Si «Mostrar a mi barbería» está
            encendido, las ven el barbero de tu cita y el dueño desde que reservas hasta que
            termina ese día. Puedes borrarlas cuando quieras. Si anotas tu cumpleaños en tu cuenta
            (día y mes, sin el año), se guarda allí y se copia a tu ficha en tus barberías que dan
            cortesía de cumpleaños; al eliminar la cuenta se borra de ella y las fichas conservan la
            suya. Puedes eliminar la cuenta desde tu perfil, con sus fotos; las citas quedan en cada
            barbería.
          </li>
          <li>
            <b>De dueños y barberos:</b> nombre y correo, para entrar a la cuenta. Del dueño,
            además, su celular, para contactarlo sobre la cuenta, la prueba y los pagos.
          </li>
          <li>
            <b>Del perfil de cada barbero:</b> foto, especialidades, redes y trabajos, para que el
            cliente le elija.
          </li>
          <li>
            <b>Si activas los avisos:</b> un identificador de tu dispositivo, para avisarte. Los
            avisos pasan por los servidores de Google. Si además aceptas los avisos de premios o el
            recordatorio para volver, se conserva hasta un año después de la cita.
          </li>
          <li>
            <b>Datos técnicos,</b> como la dirección IP, para proteger el servicio de abusos. Se
            conservan máximo 90 días.
          </li>
        </Lista>
        <p>
          No pedimos documentos de identidad, datos de salud ni datos de tarjetas, así que no los
          escribas en las notas. No vendemos tus datos ni los usamos para publicidad de terceros; solo te invitamos a
          volver si lo autorizas. Las reservas
          de menores de edad las debe hacer su madre, padre o acudiente.
        </p>
      </Seccion>

      <Seccion titulo="Qué se ve en público">
        <Lista>
          <li>El perfil del barbero y las fotos y enlaces de sus trabajos.</li>
          <li>
            Si calificas una cita, tus estrellas, tu primer nombre, el mes y tu comentario.
          </li>
        </Lista>
        <p>
          Puedes pedir que se quite una foto o un comentario. Los videos y los enlaces son de sitios
          de terceros (YouTube, TikTok, Instagram, Facebook, Google Drive o el que ponga la barbería),
          que tienen sus propias
          políticas: al tocar «Reproducir» o abrirlos, ese sitio puede guardar cookies y recibir
          datos de tu dispositivo.
        </p>
      </Seccion>

      <Seccion titulo="Quién más los trata">
        <p>
          Para funcionar usamos Neon (base de datos), Google (servidores, inicio de sesión y
          avisos), Cloudflare (la web, la verificación contra abusos, el correo y las copias de
          seguridad) y GitHub (que ejecuta la copia de seguridad, cifrada). Varios guardan datos
          fuera de Colombia, principalmente en Estados Unidos.
        </p>
        <p>
          En tu celular se guarda lo necesario para que la aplicación funcione. Al equipo de la
          barbería le queda una copia de su agenda para verla sin señal, que se borra al salir de
          la cuenta.
        </p>
      </Seccion>

      <Seccion titulo="Cuánto tiempo">
        <Lista>
          <li>
            Los datos de clientes se anonimizan después de 24 meses sin citas, o antes si lo
            pides.
          </li>
          <li>Los de dueños y barberos se guardan mientras exista la cuenta.</li>
          <li>
            Lo que se borre puede seguir en copias de seguridad cifradas hasta por 12 meses.
          </li>
        </Lista>
      </Seccion>

      <Seccion titulo="Tus derechos">
        <p>Puedes, sin costo:</p>
        <Lista>
          <li>Conocer, actualizar y corregir tus datos.</li>
          <li>Pedir que se borren o revocar la autorización.</li>
          <li>Pedir la prueba de que autorizaste y saber cómo se han usado.</li>
          <li>
            Presentar una queja ante la Superintendencia de Industria y Comercio, después de
            haber reclamado aquí.
          </li>
        </Lista>
      </Seccion>

      <Seccion titulo="Cómo pedirlo">
        <p>
          Escribe o llama a los contactos de arriba y di quién eres, qué pides y cómo responderte.
          Si eres cliente, también puedes pedirlo directamente en la barbería. Podemos pedirte
          algo que confirme que los datos son tuyos.
        </p>
        <Lista>
          <li>
            <b>Consultas:</b> se responden en máximo 10 días hábiles, que se pueden ampliar 5 más.
          </li>
          <li>
            <b>Reclamos</b> (corregir, borrar o revocar): se responden en máximo 15 días hábiles,
            que se pueden ampliar 8 más. En los dos casos te avisamos si hace falta ampliar.
          </li>
        </Lista>
      </Seccion>

      <Seccion titulo="Cambios">
        <p>
          Si la política cambia en algo importante, se publica aquí con una versión nueva antes de
          aplicarla. Las bases de datos se conservan mientras se preste el servicio y por los
          plazos de esta política.
        </p>
      </Seccion>
    </main>
  );
}
