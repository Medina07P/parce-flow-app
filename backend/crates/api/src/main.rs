use std::net::{Ipv4Addr, SocketAddr};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let puerto: u16 = match std::env::var("PORT") {
        Ok(valor) => valor.parse()?,
        Err(_) => 8080,
    };
    let direccion = SocketAddr::from((Ipv4Addr::UNSPECIFIED, puerto));
    let escucha = tokio::net::TcpListener::bind(direccion).await?;
    axum::serve(escucha, api::app()).await?;
    Ok(())
}
