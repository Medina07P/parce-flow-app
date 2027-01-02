//! Los avisos de una cita (spec 12c). Sin sesión: para el cliente, su código es la llave.

use std::sync::Arc;

use async_trait::async_trait;
use domain::{
    Fecha, cuando_en_palabras, programar_recordatorio, semanas_validas, siguiente_hora_de_contacto,
    token_valido,
};
use uuid::Uuid;

use crate::{
    Aviso, AvisosDeCambios, AvisosDeNegocio, CambioDeCita, CitaAviso, Entrega, EnviadorDeAvisos,
    ErrorAcceso, ErrorAviso, ErrorRepositorio, FirmaDeEnlaces, NovedadDeEquipo,
    ProgramadorDePremios, ProgramadorDeRecordatorios, Reloj, RepositorioAvisos, RepositorioPremios,
    Suscrito, Tarea,
};
use crate::{Preferencia, RepositorioVolver, Volver};

pub struct Avisos {
    repositorio: Arc<dyn RepositorioAvisos>,
    enviador: Arc<dyn EnviadorDeAvisos>,
    programador: Arc<dyn ProgramadorDeRecordatorios>,
    firma: Arc<dyn FirmaDeEnlaces>,
    reloj: Arc<dyn Reloj>,
    prueba: Option<Arc<AvisosDeNegocio>>,
    premios: Option<(Arc<dyn RepositorioPremios>, Arc<dyn ProgramadorDePremios>)>,
    volver: Option<(Arc<dyn RepositorioVolver>, Arc<Volver>)>,
}

fn del_repositorio(error: ErrorRepositorio) -> ErrorAviso {
    ErrorAviso(error.to_string())
}

impl Avisos {
    pub fn new(
        repositorio: Arc<dyn RepositorioAvisos>,
        enviador: Arc<dyn EnviadorDeAvisos>,
        programador: Arc<dyn ProgramadorDeRecordatorios>,
        firma: Arc<dyn FirmaDeEnlaces>,
        reloj: Arc<dyn Reloj>,
    ) -> Self {
        Self {
            repositorio,
            enviador,
            programador,
            firma,
            reloj,
            prueba: None,
            premios: None,
            volver: None,
        }
    }

    /// El aviso de fin de prueba llega por la misma tarea que los recordatorios.
    pub fn con_prueba(mut self, prueba: Arc<AvisosDeNegocio>) -> Self {
        self.prueba = Some(prueba);
        self
    }

    pub fn con_premios(
        mut self,
        repositorio: Arc<dyn RepositorioPremios>,
        programador: Arc<dyn ProgramadorDePremios>,
    ) -> Self {
        self.premios = Some((repositorio, programador));
        self
    }

    /// Marca o desmarca los premios en una suscripción ya guardada.
    pub async fn premios(&self, codigo: &str, token: &str, si: bool) -> Result<(), ErrorAcceso> {
        let (barberia, cita) = self.leer(codigo)?;
        if let Some((repositorio, _)) = &self.premios {
            repositorio.aceptar(barberia, cita, token, si).await?;
        }
        Ok(())
    }

    /// Lo que hace la tarea programada. Con error, Cloud Tasks reintenta.
    pub async fn avisar_premio(&self, barberia: Uuid, premio: Uuid) -> Result<(), ErrorAviso> {
        let Some((repositorio, programador)) = &self.premios else {
            return Ok(());
        };
        let ahora = self.reloj.segundos();
        let cuando = siguiente_hora_de_contacto(ahora);
        if cuando != ahora {
            return programador.programar_premio(barberia, premio, cuando).await;
        }
        let destinos = repositorio
            .destinos(barberia, premio)
            .await
            .map_err(del_repositorio)?;
        if destinos.is_empty() {
            return Ok(());
        }
        let mut fallo = Ok(());
        for d in destinos {
            let aviso = Aviso {
                titulo: d.barberia,
                cuerpo: "Tienes un premio.".into(),
                cita: d.cita,
                ruta: None,
            };
            match self.enviador.enviar(&d.token, &aviso).await {
                Ok(Entrega::Entregada) => {}
                Ok(Entrega::Desaparecida) => self
                    .repositorio
                    .quitar(barberia, d.cita, &d.token)
                    .await
                    .map_err(del_repositorio)?,
                Err(e) => fallo = Err(e),
            }
        }
        fallo?;
        repositorio
            .avisado(barberia, premio)
            .await
            .map_err(del_repositorio)
    }

    async fn programar_premio(&self, barberia: Uuid, cita: Uuid) -> Result<(), ErrorAviso> {
        let Some((repositorio, programador)) = &self.premios else {
            return Ok(());
        };
        let Some(premio) = repositorio
            .por_avisar(barberia, cita)
            .await
            .map_err(del_repositorio)?
        else {
            return Ok(());
        };
        let cuando = siguiente_hora_de_contacto(self.reloj.segundos());
        programador.programar_premio(barberia, premio, cuando).await
    }

    pub async fn fin_de_prueba(&self, barberia: Uuid, hasta: Fecha) -> Result<(), ErrorAviso> {
        match &self.prueba {
            Some(prueba) => prueba.fin_de_prueba(barberia, hasta).await,
            None => Ok(()),
        }
    }

    fn leer(&self, codigo: &str) -> Result<(Uuid, Uuid), ErrorAcceso> {
        self.firma.leer(codigo).ok_or(ErrorAcceso::CitaNoEncontrada)
    }

    /// Devuelve la cita, para que el celular guarde qué enlace abrir.
    pub async fn activar(&self, codigo: &str, token: &str) -> Result<Uuid, ErrorAcceso> {
        let (barberia, cita) = self.leer(codigo)?;
        if !token_valido(token) {
            return Err(ErrorAcceso::DatoNoValido("token"));
        }
        let datos = self
            .repositorio
            .cita(barberia, cita)
            .await?
            .ok_or(ErrorAcceso::CitaNoEncontrada)?;
        let ahora = self.reloj.segundos();
        if !datos.en_pie || datos.inicio <= ahora {
            return Err(ErrorAcceso::CitaCambio);
        }
        // Primero la tarea: que no quede una suscripción sin su recordatorio.
        self.programar(barberia, cita, &datos, ahora)
            .await
            .map_err(|e| {
                eprintln!("No se pudo programar el recordatorio: {e}");
                ErrorAcceso::AvisoNoProgramado
            })?;
        self.repositorio.guardar(barberia, cita, token).await?;
        Ok(cita)
    }

    pub async fn quitar(&self, codigo: &str, token: &str) -> Result<(), ErrorAcceso> {
        let (barberia, cita) = self.leer(codigo)?;
        self.repositorio.quitar(barberia, cita, token).await?;
        Ok(())
    }

    pub fn con_volver(
        mut self,
        repositorio: Arc<dyn RepositorioVolver>,
        volver: Arc<Volver>,
    ) -> Self {
        self.volver = Some((repositorio, volver));
        self
    }

    pub async fn preferencia_volver(&self, codigo: &str) -> Result<Preferencia, ErrorAcceso> {
        let (barberia, cita) = self.leer(codigo)?;
        let Some((repositorio, _)) = &self.volver else {
            return Err(ErrorAcceso::CitaNoEncontrada);
        };
        repositorio
            .preferencia(barberia, cita)
            .await?
            .ok_or(ErrorAcceso::CitaNoEncontrada)
    }

    pub async fn guardar_volver(
        &self,
        codigo: &str,
        si: bool,
        semanas: Option<u8>,
        token: Option<&str>,
    ) -> Result<(), ErrorAcceso> {
        if semanas.is_some_and(|s| !semanas_validas(s)) {
            return Err(ErrorAcceso::DatoNoValido("semanas"));
        }
        if token.is_some_and(|t| !token_valido(t)) {
            return Err(ErrorAcceso::DatoNoValido("token"));
        }
        let actual = self.preferencia_volver(codigo).await?;
        // Apagado en la barbería no se enciende; apagar siempre se puede.
        if si && !actual.ofrece {
            return Err(ErrorAcceso::CitaCambio);
        }
        let (barberia, cita) = self.leer(codigo)?;
        let Some((repositorio, _)) = &self.volver else {
            return Ok(());
        };
        repositorio
            .guardar_permiso(barberia, cita, si, semanas)
            .await?;
        if let (true, Some(token)) = (si, token) {
            self.repositorio.guardar(barberia, cita, token).await?;
            repositorio.marcar(barberia, cita, token).await?;
        }
        // El permiso queda guardado aunque no se pueda programar.
        AvisosDeCambios::volver(self, barberia, cita).await;
        Ok(())
    }

    pub async fn avisar_volver(
        &self,
        barberia: Uuid,
        cliente: Uuid,
        cuando: i64,
    ) -> Result<(), ErrorAviso> {
        match &self.volver {
            Some((_, volver)) => volver.ejecutar(barberia, cliente, cuando).await,
            None => Ok(()),
        }
    }

    async fn planear_volver(&self, barberia: Uuid, cita: Uuid) -> Result<(), ErrorAviso> {
        let Some((repositorio, volver)) = &self.volver else {
            return Ok(());
        };
        match repositorio
            .ficha(barberia, cita)
            .await
            .map_err(del_repositorio)?
        {
            Some(cliente) => volver.planear(barberia, cliente).await,
            None => Ok(()),
        }
    }

    pub fn cita_de(&self, codigo: &str) -> Result<Uuid, ErrorAcceso> {
        Ok(self.leer(codigo)?.1)
    }

    async fn programar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        datos: &CitaAviso,
        ahora: i64,
    ) -> Result<(), ErrorAviso> {
        let Some(p) = programar_recordatorio(datos.inicio, datos.plazo_h, ahora) else {
            return Ok(());
        };
        let tarea = Tarea {
            barberia,
            cita,
            inicio: datos.inicio,
            revisar: p.revisar,
        };
        self.programador.programar(&tarea, p.cuando).await
    }

    /// Lo que hace la tarea programada. Con error, Cloud Tasks reintenta.
    pub async fn recordar(&self, tarea: Tarea) -> Result<(), ErrorAviso> {
        let Tarea {
            barberia,
            cita,
            inicio,
            revisar,
        } = tarea;
        let Some(datos) = self
            .repositorio
            .cita(barberia, cita)
            .await
            .map_err(del_repositorio)?
        else {
            return Ok(());
        };
        let ahora = self.reloj.segundos();
        // Cancelada, movida o ya empezada: la tarea quedó vieja.
        if !datos.en_pie || datos.inicio != inicio || datos.inicio <= ahora {
            return Ok(());
        }
        if revisar {
            return self.programar(barberia, cita, &datos, ahora).await;
        }
        let cuando = cuando_en_palabras(datos.fecha, datos.minuto);
        let pide = if datos.asiste {
            ""
        } else {
            " Confirma que asistes o cancela."
        };
        let aviso = Aviso {
            titulo: format!("Tu cita en {}", datos.barberia),
            cuerpo: format!("Es el {cuando}{}{pide}", punto(&cuando)),
            cita,
            ruta: None,
        };
        let pendientes = self
            .suscritos(barberia, cita)
            .await?
            .into_iter()
            .filter(|s| s.recordado_de != Some(inicio))
            .collect();
        self.repartir(barberia, cita, pendientes, &aviso, Some(inicio))
            .await
    }

    async fn suscritos(&self, barberia: Uuid, cita: Uuid) -> Result<Vec<Suscrito>, ErrorAviso> {
        self.repositorio
            .suscritos(barberia, cita)
            .await
            .map_err(del_repositorio)
    }

    /// Intenta con todos; con `recordado`, anota a quién ya le llegó.
    async fn repartir(
        &self,
        barberia: Uuid,
        cita: Uuid,
        a: Vec<Suscrito>,
        aviso: &Aviso,
        recordado: Option<i64>,
    ) -> Result<(), ErrorAviso> {
        let mut fallo = Ok(());
        for s in a {
            match self.enviador.enviar(&s.token, aviso).await {
                Ok(Entrega::Entregada) => {
                    if let Some(inicio) = recordado {
                        self.repositorio
                            .recordado(barberia, cita, &s.token, inicio)
                            .await
                            .map_err(del_repositorio)?;
                    }
                }
                Ok(Entrega::Desaparecida) => self
                    .repositorio
                    .quitar(barberia, cita, &s.token)
                    .await
                    .map_err(del_repositorio)?,
                Err(e) => fallo = Err(e),
            }
        }
        fallo
    }

    async fn contar(
        &self,
        barberia: Uuid,
        cita: Uuid,
        cambio: CambioDeCita,
    ) -> Result<(), ErrorAviso> {
        let suscritos = self.suscritos(barberia, cita).await?;
        if suscritos.is_empty() {
            return Ok(());
        }
        let Some(datos) = self
            .repositorio
            .cita(barberia, cita)
            .await
            .map_err(del_repositorio)?
        else {
            return Ok(());
        };
        let cuando = cuando_en_palabras(datos.fecha, datos.minuto);
        let (titulo, cuerpo) = match cambio {
            CambioDeCita::Movida => (
                "Tu cita cambió",
                format!("{}: ahora es el {cuando}{}", datos.barberia, punto(&cuando)),
            ),
            CambioDeCita::Cancelada => (
                "Tu cita fue cancelada",
                format!(
                    "{} canceló tu cita del {cuando}{}",
                    datos.barberia,
                    punto(&cuando)
                ),
            ),
        };
        let aviso = Aviso {
            titulo: titulo.into(),
            cuerpo,
            cita,
            ruta: None,
        };
        // El recordatorio se programa aunque el envío falle.
        let enviado = self.repartir(barberia, cita, suscritos, &aviso, None).await;
        if cambio == CambioDeCita::Movida {
            self.programar(barberia, cita, &datos, self.reloj.segundos())
                .await?;
        }
        enviado
    }

    async fn mover_recordatorio(&self, barberia: Uuid, cita: Uuid) -> Result<(), ErrorAviso> {
        if self.suscritos(barberia, cita).await?.is_empty() {
            return Ok(());
        }
        let Some(datos) = self
            .repositorio
            .cita(barberia, cita)
            .await
            .map_err(del_repositorio)?
        else {
            return Ok(());
        };
        self.programar(barberia, cita, &datos, self.reloj.segundos())
            .await
    }

    async fn contar_al_equipo(
        &self,
        barberia: Uuid,
        cita: Uuid,
        que: NovedadDeEquipo,
        autor: Option<Uuid>,
    ) -> Result<(), ErrorAviso> {
        let tambien = match que {
            NovedadDeEquipo::HoraCambiada { barbero, .. } => Some(barbero),
            NovedadDeEquipo::Reservada | NovedadDeEquipo::Cancelada => None,
        };
        let destinos = self
            .repositorio
            .equipo(barberia, cita, autor, tambien)
            .await
            .map_err(del_repositorio)?;
        // Solo cuando cancela el cliente (`autor` vacío): ahí se libera un cupo sin que el
        // equipo lo sepa.
        let esperan = match (que, autor) {
            (NovedadDeEquipo::Cancelada, None) => self
                .repositorio
                .en_espera(barberia, cita)
                .await
                .map_err(del_repositorio)?,
            _ => 0,
        };
        let mut fallo = Ok(());
        for d in destinos {
            let ahora = cuando_en_palabras(d.fecha, d.minuto);
            let breve = format!("{}, {}: {ahora}", d.nombre, d.servicio);
            let (titulo, cuerpo) = match que {
                NovedadDeEquipo::Reservada => ("Reserva nueva".to_owned(), breve),
                NovedadDeEquipo::Cancelada => (
                    "Cita cancelada".to_owned(),
                    if esperan == 0 {
                        breve
                    } else {
                        format!("{breve}{} Hay {esperan} en espera.", punto(&breve))
                    },
                ),
                NovedadDeEquipo::HoraCambiada { fecha, minuto, .. } => {
                    let antes = cuando_en_palabras(fecha, minuto);
                    (
                        format!("{} cambió la hora", d.nombre),
                        format!(
                            "{}. Antes: {antes}{} Ahora: {ahora}{}",
                            d.servicio,
                            punto(&antes),
                            punto(&ahora)
                        ),
                    )
                }
            };
            let aviso = Aviso {
                titulo,
                cuerpo,
                cita,
                ruta: Some(format!("/b/{}/panel?fecha={}", d.slug, d.fecha)),
            };
            match self.enviador.enviar(&d.token, &aviso).await {
                Ok(Entrega::Entregada) => {}
                Ok(Entrega::Desaparecida) => self
                    .repositorio
                    .olvidar_equipo(barberia, cita, &d.token)
                    .await
                    .map_err(del_repositorio)?,
                Err(e) => fallo = Err(e),
            }
        }
        fallo
    }
}

/// «3:00 p. m.» ya termina en punto.
fn punto(frase: &str) -> &'static str {
    if frase.ends_with('.') { "" } else { "." }
}

#[async_trait]
impl AvisosDeCambios for Avisos {
    async fn cambio(&self, barberia: Uuid, cita: Uuid, cambio: CambioDeCita) {
        if let Err(e) = self.contar(barberia, cita, cambio).await {
            eprintln!("No se pudo avisar el cambio de la cita: {e}");
        }
    }

    async fn reprogramar(&self, barberia: Uuid, cita: Uuid) {
        if let Err(e) = self.mover_recordatorio(barberia, cita).await {
            eprintln!("No se pudo mover el recordatorio: {e}");
        }
    }

    async fn premio(&self, barberia: Uuid, cita: Uuid) {
        if let Err(e) = self.programar_premio(barberia, cita).await {
            eprintln!("No se pudo programar el aviso del premio: {e}");
        }
    }

    async fn volver(&self, barberia: Uuid, cita: Uuid) {
        if let Err(e) = self.planear_volver(barberia, cita).await {
            eprintln!("No se pudo programar el recordatorio para volver: {e}");
        }
    }

    async fn equipo(&self, barberia: Uuid, cita: Uuid, que: NovedadDeEquipo, autor: Option<Uuid>) {
        if let Err(e) = self.contar_al_equipo(barberia, cita, que, autor).await {
            eprintln!("No se pudo avisar al equipo: {e}");
        }
    }
}
