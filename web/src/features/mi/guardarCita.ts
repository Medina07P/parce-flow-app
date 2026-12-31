import { pedir } from '../../api/cliente';
import type { Auth } from '../../sesion/auth';

export async function guardarCita(auth: Auth, codigo: string) {
  await pedir('/mi/citas', await auth.token(), {
    metodo: 'POST',
    cabeceras: { 'X-Codigo-Cita': codigo },
  });
}
