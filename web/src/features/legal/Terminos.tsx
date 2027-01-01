import { Link } from 'react-router';
import { Contacto, Lista, Seccion } from './partes';

export function Terminos() {
  return (
    <main className="mx-auto max-w-md space-y-6 p-4">
      <header className="space-y-2">
        <h1 className="text-3xl">Términos del servicio</h1>
        <p className="text-sm text-suave">Versión 2026-12-31.3. Rigen desde el 31 de diciembre de 2026.</p>
        <p>
          Estas son las condiciones para que una barbería use parce-flow. Incluyen, como anexo, el
          contrato de transmisión de datos personales. Quien reserva una cita no paga nada a
          parce-flow: contrata el servicio de la barbería.
        </p>
        <button type="button" className="boton w-full print:hidden" onClick={() => window.print()}>
          Imprimir o guardar
        </button>
      </header>

      <Seccion titulo="1. El servicio">
        <p>parce-flow es una aplicación web que le permite a una barbería:</p>
        <Lista>
          <li>Recibir reservas desde una página propia.</li>
          <li>Llevar la agenda, los servicios, los barberos, los horarios y los clientes.</li>
          <li>Recibir calificaciones y mostrar el perfil y los trabajos de sus barberos.</li>
          <li>Marcar la asistencia y anotar citas sin señal, que suben al volver la conexión.</li>
        </Lista>
        <p>
          Los avisos al dispositivo dependen de que la persona los active y de que su celular los
          permita. No reemplazan la atención de la barbería a su agenda. parce-flow no presta
          servicios de barbería ni cobra a los clientes por sus cortes.
        </p>
      </Seccion>

      <Seccion titulo="2. Cuentas y aceptación">
        <p>
          El dueño puede crear la cuenta de su barbería o recibir una invitación. Al crearla
          acepta con una casilla estos términos y su anexo, y parce-flow guarda la versión y la
          fecha. Cuando la crea parce-flow, el dueño los acepta por escrito, desde su correo o por
          mensaje. El dueño responde por los accesos que da a su equipo y cada persona por cuidar
          su contraseña.
        </p>
      </Seccion>

      <Seccion titulo="Cuenta de cliente">
        <p>
          Quien reserva puede crear una cuenta para guardar sus citas. Es opcional, gratuita y
          personal: no hace falta para reservar. Se puede eliminar en cualquier momento desde el
          perfil; las citas siguen en la barbería donde se pidieron.
        </p>
        <p>
          La barbería solo puede enviarte recordatorios para volver si tú los autorizas.
        </p>
        <p>
          Las fotos que subas son tu responsabilidad. Si pones como referencia la foto de otra
          persona, asegúrate de poder usarla. No subas fotos ofensivas ni de menores de edad que no
          estén a tu cargo.
        </p>
      </Seccion>

      <Seccion titulo="3. Precio y pago">
        <Lista>
          <li>$ 40.000 pesos colombianos al mes por barbería. Es el valor total a pagar.</li>
          <li>
            Los primeros 7 días, contando el del registro, son de prueba y sin costo. Al terminar
            no hay días de gracia.
          </li>
          <li>
            Se paga por mes anticipado, por el medio que se acuerde. No hay cobro automático ni se
            piden datos de tarjetas en la aplicación.
          </li>
          <li>Un cambio de precio se avisa con 30 días y no afecta lo ya pagado.</li>
        </Lista>
      </Seccion>

      <Seccion titulo="4. Si no se paga">
        <Lista>
          <li>
            Después de un mes pagado hay 5 días de gracia, con el servicio completo.
          </li>
          <li>
            Pasados esos días, la barbería deja de recibir reservas nuevas. Su equipo puede seguir
            entrando y ver sus datos.
          </li>
          <li>Al pagar, las reservas vuelven. No se borra nada por mora.</li>
        </Lista>
      </Seccion>

      <Seccion titulo="5. Retracto y cancelación">
        <p>
          Si según la Ley 1480 de 2011 eres consumidor, tienes derecho de retracto: puedes
          desistir dentro de los 5 días hábiles siguientes a la contratación, salvo que la
          prestación del servicio pagado ya haya comenzado con tu acuerdo. Se te devuelve lo
          pagado, sin descuentos, en máximo 30 días calendario. Para ejercerlo basta un mensaje a
          los contactos de abajo.
        </p>
        <p>
          Además, cualquier barbería puede dejar el servicio cuando quiera, sin multa ni
          permanencia mínima. Lo ya pagado cubre hasta el final del mes.
        </p>
      </Seccion>

      <Seccion titulo="6. Obligaciones de la barbería">
        <Lista>
          <li>Publicar información cierta: nombre, servicios, precios, horarios y fotos.</li>
          <li>Tener derecho sobre las fotos y videos que suba, y permiso de quienes aparezcan.</li>
          <li>Pedir la autorización de los clientes que anote a mano.</li>
          <li>Atender las citas y responder a sus clientes por el servicio de barbería.</li>
          <li>
            No usar el servicio para actividades ilícitas, envíos no solicitados ni para afectar a
            otras barberías o a la plataforma.
          </li>
        </Lista>
      </Seccion>

      <Seccion titulo="7. Contenido">
        <p>
          Las fotos, textos y marcas de la barbería siguen siendo suyos. Autoriza a parce-flow a
          mostrarlos en su página mientras use el servicio. El software y la marca parce-flow son
          de parce-flow. Se puede retirar el contenido que infrinja la ley o los derechos de otra
          persona.
        </p>
      </Seccion>

      <Seccion titulo="8. Disponibilidad y responsabilidad">
        <p>
          parce-flow procura que el servicio esté disponible y hace copias de seguridad, pero puede
          haber interrupciones por mantenimiento, fallas de proveedores o de internet. Responde
          por los daños que cause su incumplimiento en los términos de la ley colombiana. No
          responde por el corte que presta la barbería, por datos que esta escriba mal ni por
          fallas del dispositivo o la red de quien usa el servicio. Nada de esto limita los
          derechos que la ley le da al consumidor.
        </p>
      </Seccion>

      <Seccion titulo="9. Suspensión y terminación">
        <p>
          parce-flow puede suspender una barbería que incumpla estos términos o ponga en riesgo el
          servicio o a otras personas, explicando el motivo. Una barbería suspendida no recibe
          reservas ni deja entrar a su equipo. Si parce-flow decide dejar de prestar el servicio,
          avisa con 30 días y devuelve lo pagado por el tiempo no usado.
        </p>
        <p>
          Al terminar, la barbería puede pedir una copia de sus datos dentro de los 30 días
          siguientes. Después se borran, como dice el anexo.
        </p>
      </Seccion>

      <Seccion titulo="10. Peticiones, quejas y reclamos">
        <p>Se reciben en estos contactos:</p>
        <Contacto />
        <p>
          Cada una se responde con un número de radicado y la fecha y hora en que llegó, y en
          máximo 15 días hábiles. También puedes acudir a la{' '}
          <a
            className="font-bold text-acento underline"
            href="https://www.sic.gov.co"
            target="_blank"
            rel="noopener noreferrer"
          >
            Superintendencia de Industria y Comercio
          </a>
          .
        </p>
      </Seccion>

      <Seccion titulo="11. Ley aplicable y cambios">
        <p>
          Rigen las leyes de Colombia. Las diferencias se intentan resolver primero de forma
          directa y, si no se logra, ante las autoridades competentes. Los cambios a estos
          términos se avisan con 30 días; quien no los acepte puede dejar el servicio sin costo.
        </p>
      </Seccion>

      <header className="space-y-2 border-t border-borde pt-6">
        <h2 className="text-2xl">Anexo: Contrato de transmisión de datos personales</h2>
        <p>
          Entre cada barbería, como <b>responsable</b> del tratamiento, y parce-flow, como{' '}
          <b>encargado</b>, según la Ley 1581 de 2012 y el artículo 2.2.2.25.5.2 del Decreto 1074
          de 2015.
        </p>
      </header>

      <Seccion titulo="A. Alcance">
        <Lista>
          <li>
            <b>Titulares:</b> los clientes de la barbería y su equipo.
          </li>
          <li>
            <b>Datos:</b> nombre, apellido, celular, nota de la cita, historial de citas,
            calificaciones e identificador del dispositivo si se activan los avisos; del equipo,
            nombre, correo y perfil.
          </li>
          <li>
            <b>Actividades:</b> recoger, guardar, consultar, mostrar al equipo autorizado, enviar
            avisos, respaldar, anonimizar y borrar.
          </li>
          <li>
            <b>Finalidad:</b> gestionar reservas y atención y, si el cliente lo autoriza, recordarle
            volver. Ninguna otra.
          </li>
          <li>
            <b>Duración:</b> mientras la barbería use el servicio y hasta completar la devolución
            o el borrado.
          </li>
        </Lista>
      </Seccion>

      <Seccion titulo="B. Obligaciones de parce-flow">
        <Lista>
          <li>
            Dar tratamiento a los datos, a nombre de la barbería, conforme a los principios que
            los protegen.
          </li>
          <li>
            Salvaguardar la seguridad de las bases de datos: cifrado en tránsito, separación entre
            barberías, permisos por rol y copias cifradas.
          </li>
          <li>Guardar confidencialidad, también después de terminado el contrato.</li>
          <li>
            Aplicar la{' '}
            <Link to="/privacidad" className="font-bold text-acento underline">
              política de tratamiento de datos
            </Link>{' '}
            y tratarlos solo para la finalidad que los titulares autorizaron.
          </li>
          <li>
            Pasar a la barbería las solicitudes de sus clientes en máximo 2 días hábiles y ayudar
            a responderlas.
          </li>
          <li>
            Avisar a la barbería de un incidente de seguridad en máximo 3 días hábiles desde que
            se detecte, con lo que se sepa y las medidas tomadas.
          </li>
          <li>Dar la información que la barbería necesite para demostrar el cumplimiento.</li>
          <li>
            Al terminar, entregar una copia si se pide y borrar los datos en los 45 días
            siguientes. En las copias de seguridad cifradas pueden quedar hasta 12 meses, sin
            usarse.
          </li>
        </Lista>
      </Seccion>

      <Seccion titulo="C. Obligaciones de la barbería">
        <Lista>
          <li>
            Adoptar esa política de tratamiento para los datos recogidos con parce-flow, o publicar
            la suya, e informar a sus clientes quién es.
          </li>
          <li>Obtener y conservar la autorización de sus clientes y atender sus reclamos.</li>
          <li>Dar acceso solo a quien lo necesite y quitarlo cuando deje el equipo.</li>
        </Lista>
      </Seccion>

      <Seccion titulo="D. Otros proveedores">
        <p>
          La barbería autoriza a parce-flow a apoyarse en Neon (base de datos), Google
          (servidores, inicio de sesión y avisos), Cloudflare (web, verificación, correo y copias)
          y GitHub (ejecuta la copia cifrada), que pueden tratar datos fuera de Colombia,
          principalmente en Estados Unidos. Un proveedor nuevo se avisa antes de usarlo.
        </p>
      </Seccion>
    </main>
  );
}
