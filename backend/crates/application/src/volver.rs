//! Los recordatorios para volver (spec 18): una sola tarea viva por ficha.

use std::sync::Arc;

use domain::{EstadoBarberia, PasoDeVolver, siguiente_paso};
use uuid::Uuid;

use crate::{
    Aviso, Entrega, EnviadorDeAvisos, ErrorAviso, ErrorRepositorio, EstadoVolver,
    ProgramadorDeVolver, Reloj, RepositorioAvisos, RepositorioVolver,
};

/// Cloud Tasks no programa a más de 30 días.
const MAXIMO: i64 = 29 * 86_400;

pub struct Volver {
    repositorio: Arc<dyn RepositorioVolver>,
    suscripciones: Arc<dyn RepositorioAvisos>,
    enviador: Arc<dyn EnviadorDeAvisos>,
    programador: Arc<dyn ProgramadorDeVolver>,
    reloj: Arc<dyn Reloj>,
}

fn del_repositorio(error: ErrorRepositorio) -> ErrorAviso {
    ErrorAviso(error.to_string())
}

impl Volver {
    pub fn new(
        repositorio: Arc<dyn RepositorioVolver>,
        suscripciones: Arc<dyn RepositorioAvisos>,
        enviador: Arc<dyn EnviadorDeAvisos>,
        programador: Arc<dyn ProgramadorDeVolver>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            repositorio,
            suscripciones,
            enviador,
            programador,
            reloj,
        }
    }

    async fn estado(
        &self,
        barberia: Uuid,
        cliente: Uuid,
    ) -> Result<Option<EstadoVolver>, ErrorAviso> {
        let estado = self
            .repositorio
            .estado(barberia, cliente)
            .await
            .map_err(del_repositorio)?;
        Ok(estado)
    }

    fn paso(&self, e: &EstadoVolver) -> Option<PasoDeVolver> {
        let hoy = self.reloj.hoy(&e.zona_horaria);
        let recibe = EstadoBarberia::calcular(hoy, e.paga_hasta, e.suspendida, e.en_prueba)
            .recibe_reservas();
        if !e.activo || !recibe {
            return None;
        }
        siguiente_paso(&e.historial, self.reloj.segundos())
    }

    pub async fn planear(&self, barberia: Uuid, cliente: Uuid) -> Result<(), ErrorAviso> {
        let Some(estado) = self.estado(barberia, cliente).await? else {
            return Ok(());
        };
        let limite = self.reloj.segundos() + MAXIMO;
        let cuando = self.paso(&estado).map(|p| p.cuando().min(limite));
        if cuando == estado.programado {
            return Ok(());
        }
        // Primero la tarea: si falla, no queda anotada una que no existe.
        if let Some(cuando) = cuando {
            self.programador
                .programar_volver(barberia, cliente, cuando)
                .await?;
        }
        self.repositorio
            .programado(barberia, cliente, cuando)
            .await
            .map_err(del_repositorio)
    }

    pub async fn ejecutar(
        &self,
        barberia: Uuid,
        cliente: Uuid,
        cuando: i64,
    ) -> Result<(), ErrorAviso> {
        let Some(estado) = self.estado(barberia, cliente).await? else {
            return Ok(());
        };
        // Otra tarea la reemplazó.
        if estado.programado != Some(cuando) {
            return Ok(());
        }
        let toca = match self.paso(&estado) {
            Some(PasoDeVolver::Enviar { numero, cuando }) if cuando <= self.reloj.segundos() => {
                Some(numero)
            }
            _ => None,
        };
        let mut sin_dispositivos = false;
        if let Some(numero) = toca {
            sin_dispositivos = !self.enviar(barberia, cliente, numero, &estado).await?;
        }
        self.repositorio
            .programado(barberia, cliente, None)
            .await
            .map_err(del_repositorio)?;
        if sin_dispositivos {
            return Ok(());
        }
        self.planear(barberia, cliente).await
    }

    /// `false`: no hay a quién.
    async fn enviar(
        &self,
        barberia: Uuid,
        cliente: Uuid,
        numero: u8,
        estado: &EstadoVolver,
    ) -> Result<bool, ErrorAviso> {
        let destinos = self
            .repositorio
            .destinos(barberia, cliente)
            .await
            .map_err(del_repositorio)?;
        let Some(ultima) = estado.historial.visitas.iter().max().copied() else {
            return Ok(false);
        };
        let mut entregados = false;
        let mut fallo = Ok(());
        for d in destinos {
            let servicios: Vec<String> = d.servicios.iter().map(Uuid::to_string).collect();
            let aviso = Aviso {
                titulo: estado.barberia.clone(),
                cuerpo: "¿Agendamos tu próximo corte?".into(),
                cita: d.cita,
                ruta: Some(format!(
                    "/b/{}?barbero={}&servicios={}",
                    estado.slug,
                    d.barbero,
                    servicios.join(",")
                )),
            };
            match self.enviador.enviar(&d.token, &aviso).await {
                Ok(Entrega::Entregada) => entregados = true,
                Ok(Entrega::Desaparecida) => self
                    .suscripciones
                    .quitar(barberia, d.cita, &d.token)
                    .await
                    .map_err(del_repositorio)?,
                Err(e) => fallo = Err(e),
            }
        }
        fallo?;
        if entregados {
            self.repositorio
                .enviado(barberia, cliente, ultima, numero)
                .await
                .map_err(del_repositorio)?;
        }
        Ok(entregados)
    }
}
