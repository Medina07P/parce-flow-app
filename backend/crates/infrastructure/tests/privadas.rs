//! Las fotos de clientes no salen por el almacén de las públicas.

use application::AlmacenDeImagenes;
use domain::TipoImagen;
use infrastructure::disco::AlmacenEnDisco;

#[tokio::test]
async fn lo_privado_no_lo_lee_el_almacen_publico() {
    let carpeta = std::env::temp_dir().join(format!("parce-privadas-{}", std::process::id()));
    let publico = AlmacenEnDisco::new(carpeta.clone());
    let privado = AlmacenEnDisco::privado(carpeta);
    let nombre = privado
        .guardar(TipoImagen::Jpeg, &[0xFF, 0xD8, 0xFF])
        .await
        .unwrap();
    assert!(privado.leer(&nombre).await.unwrap().is_some());
    assert!(publico.leer(&nombre).await.unwrap().is_none());
    let con_ruta = format!("privadas/{nombre}");
    assert!(publico.leer(&con_ruta).await.unwrap().is_none());
    privado.borrar(&nombre).await.unwrap();
    assert!(privado.leer(&nombre).await.unwrap().is_none());
}
