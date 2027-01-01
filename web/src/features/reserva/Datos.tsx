import { Link } from 'react-router';
import { CampoCumple, type Cumple } from '../fidelidad/CampoCumple';
import { Paso } from './Paso';
import { Turnstile } from './Turnstile';

export interface DatosCliente {
  nombre: string;
  apellido: string;
  celular: string;
  nota: string;
  autoriza: boolean;
  cumple: Cumple | null;
  volver: boolean;
}

export const SIN_DATOS: DatosCliente = {
  nombre: '',
  apellido: '',
  celular: '',
  nota: '',
  autoriza: false,
  cumple: null,
  volver: false,
};

export function PasoDatos({
  barberia,
  datos,
  cambiar,
  campo,
  intento,
  alTener,
  cortesia,
  ofreceVolver,
}: {
  barberia: string;
  datos: DatosCliente;
  cambiar: (cambio: Partial<DatosCliente>) => void;
  /** El dato que el servidor rechazó. */
  campo?: string;
  intento: number;
  alTener: (comprobante: string) => void;
  /** Lo que da la barbería por cumpleaños. */
  cortesia?: string;
  /** La barbería tiene los recordatorios encendidos. */
  ofreceVolver?: boolean;
}) {
  const texto = (nombre: 'nombre' | 'apellido' | 'celular') => ({
    className: 'campo mt-1 aria-invalid:border-peligro',
    'aria-invalid': campo === nombre || undefined,
    value: datos[nombre],
    onChange: (e: { target: { value: string } }) => cambiar({ [nombre]: e.target.value }),
  });
  return (
    <Paso numero={4} titulo="Tus datos">
      <div className="space-y-4">
        <div className="grid grid-cols-2 items-start gap-2">
          <label className="block min-w-0 font-bold">
            Nombre
            <input {...texto('nombre')} autoComplete="given-name" maxLength={80} />
          </label>
          <label className="block min-w-0 font-bold">
            Apellido
            <input {...texto('apellido')} autoComplete="family-name" maxLength={80} />
          </label>
        </div>
        <div>
          <label className="block font-bold">
            Celular
            <input
              {...texto('celular')}
              type="tel"
              inputMode="tel"
              autoComplete="tel"
              aria-describedby="ayuda-celular"
            />
          </label>
          <p id="ayuda-celular" className="mt-1 text-sm text-suave">
            10 dígitos. Con + si es de otro país.
          </p>
        </div>
        <div>
          <label className="block font-bold">
            Nota (opcional)
            <textarea
              className="campo mt-1 py-2"
              rows={2}
              maxLength={200}
              aria-describedby="ayuda-nota"
              value={datos.nota}
              onChange={(e) => cambiar({ nota: e.target.value })}
            />
          </label>
          <p id="ayuda-nota" className="mt-1 text-sm text-suave">
            No escribas datos de salud.
          </p>
        </div>
        {cortesia && (
          <fieldset>
            <legend className="font-bold">Cumpleaños (opcional)</legend>
            <p className="mb-1 text-sm text-suave">
              Regalo de {barberia} por tu cumpleaños: {cortesia}. Anótalo al menos 7 días antes.
            </p>
            <CampoCumple valor={datos.cumple} cambiar={(cumple) => cambiar({ cumple })} />
          </fieldset>
        )}
        {ofreceVolver && (
          <label className="flex min-h-11 cursor-pointer items-start gap-3">
            <input
              type="checkbox"
              className="mt-0.5 size-6 shrink-0 accent-acento"
              checked={datos.volver}
              onChange={(e) => cambiar({ volver: e.target.checked })}
            />
            <span>
              Avísame cuando me toque volver
              <span className="block text-sm text-suave">
                La barbería puede escribirte por notificación o WhatsApp.
              </span>
            </span>
          </label>
        )}
        <label className="flex min-h-11 cursor-pointer items-start gap-3">
          <input
            type="checkbox"
            className="mt-0.5 size-6 shrink-0 accent-acento"
            checked={datos.autoriza}
            onChange={(e) => cambiar({ autoriza: e.target.checked })}
          />
          <span>
            Autorizo a {barberia} a tratar mi nombre y celular para gestionar mi cita y contactarme
            sobre ella, según la{' '}
            <Link to="/privacidad" target="_blank" className="font-bold text-acento underline">
              política de tratamiento
            </Link>
            . Puedo conocer, actualizar o pedir que se borren mis datos.
          </span>
        </label>
        <Turnstile key={intento} alTener={alTener} />
      </div>
    </Paso>
  );
}
