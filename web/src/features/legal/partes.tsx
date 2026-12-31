import type { ReactNode } from 'react';

const CORREO = 'privacidad@parceflow.com';

export function Seccion({ titulo, children }: { titulo: string; children: ReactNode }) {
  return (
    <section className="space-y-2">
      <h2 className="text-xl">{titulo}</h2>
      {children}
    </section>
  );
}

export function Lista({ children }: { children: ReactNode }) {
  return <ul className="list-disc space-y-1 pl-5">{children}</ul>;
}

export function Contacto() {
  return (
    <Lista>
      <li>
        Correo:{' '}
        <a className="font-bold text-acento underline" href={`mailto:${CORREO}`}>
          {CORREO}
        </a>
      </li>
      <li>
        Teléfono:{' '}
        <a className="font-bold text-acento underline" href="tel:+573014518350">
          301 451 8350
        </a>
      </li>
    </Lista>
  );
}
