import { useEffect, type Dispatch, type SetStateAction } from 'react';
import { pedir } from '../../api/cliente';
import type { CuentaCliente } from '../../api/tipos';
import { useSesion } from '../../sesion/contexto';
import type { DatosCliente } from '../reserva/Datos';

/** Llena la reserva con los datos de la cuenta, sin pisar lo que ya se escribió. */
export function useDatosDeMiCuenta(llenar: Dispatch<SetStateAction<DatosCliente>>) {
  const { auth, usuario } = useSesion();
  useEffect(() => {
    if (!usuario) return;
    let vigente = true;
    auth
      .token()
      .then((token) => pedir<CuentaCliente>('/mi/cuenta', token))
      .then(
        (cuenta) => {
          if (!vigente) return;
          const [nombre, ...resto] = cuenta.nombre.split(' ');
          llenar((d) => ({
            ...d,
            nombre: d.nombre || nombre,
            apellido: d.apellido || resto.join(' '),
            celular: d.celular || (cuenta.celular ?? ''),
          }));
        },
        // Sin cuenta o sin red se escribe a mano, como siempre.
        () => {},
      );
    return () => {
      vigente = false;
    };
  }, [auth, usuario, llenar]);
}
