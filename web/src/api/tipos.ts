/** Los tipos salen de `esquema.d.ts`, generado con `npm run api:tipos`. */
import type { components } from './esquema';

type Esquemas = components['schemas'];

export type Rol = Esquemas['RolCodigo'];
export type Estado = Esquemas['EstadoCodigo'];
export type BarberiaResumen = Esquemas['BarberiaResumen'];
export type Yo = Esquemas['YoRespuesta'];
export type PanelBarberia = Esquemas['PanelRespuesta'];
export type BarberiaFila = Esquemas['BarberiaFila'];
export type DetalleBarberia = Esquemas['DetalleRespuesta'];
export type Servicio = Esquemas['ServicioRespuesta'];
export type Barbero = Esquemas['BarberoRespuesta'];
export type AjustesBarberia = Esquemas['AjustesRespuesta'];
export type MiPaginaDatos = Esquemas['PaginaRespuesta'];
export type Jornada = Esquemas['JornadaDato'];
export type Permiso = Esquemas['PermisoRespuesta'];
export type PortadaPublica = Esquemas['PortadaRespuesta'];
export type ServicioOfrecido = Esquemas['ServicioOfrecido'];
export type BarberoOfrecido = Esquemas['BarberoOfrecido'];
export type HorasLibres = Esquemas['HorasRespuesta'];
export type CitaCreada = Esquemas['CitaRespuesta'];
export type DiaAgenda = Esquemas['DiaRespuesta'];
export type CitaAgenda = Esquemas['CitaAgendaRespuesta'];
export type EstadoCita = Esquemas['EstadoCitaCodigo'];
export type ColumnaAgenda = Esquemas['ColumnaRespuesta'];
export type PermisosBarbero = Esquemas['PermisosDato'];
export type PeticionCita = Esquemas['NuevaCitaPeticion'];
export type PeticionMover = Esquemas['MoverPeticion'];
export type Faltas = Esquemas['FaltasRespuesta'];

export type EnlaceDeCita = Esquemas['EnlaceRespuesta'];
export type CambioHoraPeticion = Esquemas['CambioHoraPeticion'];
export type CuentaCliente = Esquemas['CuentaRespuesta'];
export type MiCita = Esquemas['MiCita'];
export type MiBarberia = Esquemas['MiBarberiaRespuesta'];
export type Corte = Esquemas['CorteRespuesta'];
export type MisCitas = Esquemas['MisCitasRespuesta'];
export type ListaClientes = Esquemas['ListaClientesRespuesta'];
export type ClienteFila = Esquemas['ClienteFilaRespuesta'];
export type FichaCliente = Esquemas['FichaRespuesta'];
export type CitaCliente = Esquemas['CitaClienteRespuesta'];
export type NotaCliente = Esquemas['NotaRespuesta'];

export type Album = Esquemas['AlbumRespuesta'];
export type PublicacionPortafolio = Esquemas['PublicacionDato'];
export type Trabajos = Esquemas['TrabajosRespuesta'];
export type Opiniones = Esquemas['OpinionesRespuesta'];
export type CalificacionesDelEquipo = Esquemas['CalificacionesRespuesta'];
export type ProgramaFidelidad = Esquemas['ProgramaDato'];
export type FidelidadCita = Esquemas['FidelidadCitaRespuesta'];
export type FidelidadCliente = Esquemas['FidelidadClienteRespuesta'];
export type Cumpleanero = Esquemas['CumpleaneroDato'];
export type Invitar = Esquemas['InvitarRespuesta'];
export type AjustesCajaDatos = Esquemas['AjustesCajaDato'];
export type DiaCaja = Esquemas['DiaCajaRespuesta'];
export type Cobro = Esquemas['CobroDato'];
export type Medio = Esquemas['MedioCodigo'];
