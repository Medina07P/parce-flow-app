export type Rol = 'dueno' | 'barbero';
export type Estado = 'al_dia' | 'en_gracia' | 'vencida' | 'suspendida';

export interface BarberiaResumen {
  id: string;
  slug: string;
  nombre: string;
  rol: Rol;
}

export interface Yo {
  correo: string;
  es_superadmin: boolean;
  barberias: BarberiaResumen[];
}

export interface PanelBarberia extends BarberiaResumen {
  estado: Estado;
}
