import { Navigate } from 'react-router';
import { Cargando } from '../../componentes/Estados';
import { useSesion } from '../../sesion/contexto';
import { Formulario } from './Formulario';
import { Verificar } from './Verificar';

export function Entrar() {
  const { usuario } = useSesion();
  if (usuario === undefined) return <Cargando />;
  if (usuario?.verificado) return <Navigate to="/" replace />;
  if (usuario) return <Verificar />;
  return <Formulario intro="¡Quiubo! Entra a ver tu barbería." />;
}
