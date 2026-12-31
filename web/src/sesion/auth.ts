/** Puerto de identidad. La web no depende de Firebase fuera de `firebase.ts`. */
export interface UsuarioSesion {
  correo: string;
  verificado: boolean;
}

export interface Auth {
  observar(alCambiar: (usuario: UsuarioSesion | null) => void): () => void;
  entrarConGoogle(): Promise<void>;
  entrarConCorreo(correo: string, clave: string): Promise<void>;
  crearCuenta(correo: string, clave: string): Promise<void>;
  recuperarClave(correo: string): Promise<void>;
  reenviarVerificacion(): Promise<void>;
  /** Vuelve a leer la cuenta para saber si ya se verificó el correo. */
  actualizar(): Promise<void>;
  token(): Promise<string>;
  /** Borra el acceso (correo o Google) de quien está dentro. */
  borrarUsuario(): Promise<void>;
  /** La foto de la cuenta de Google, si entró con ella. */
  fotoDeGoogle(): string | null;
  salir(): Promise<void>;
}
