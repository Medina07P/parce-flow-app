use application::AlmacenDeImagenes;
use domain::TipoImagen;
use infrastructure::disco::AlmacenEnDisco;

fn carpeta() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("parce-fotos-{}", uuid::Uuid::new_v4()))
}

#[tokio::test]
async fn guarda_lee_y_borra() {
    let ruta = carpeta();
    let almacen = AlmacenEnDisco::new(ruta.clone());
    let nombre = almacen.guardar(TipoImagen::Png, b"datos").await.unwrap();
    assert!(nombre.ends_with(".png"));
    assert_eq!(
        almacen.leer(&nombre).await.unwrap(),
        Some((TipoImagen::Png, b"datos".to_vec()))
    );
    almacen.borrar(&nombre).await.unwrap();
    almacen.borrar(&nombre).await.unwrap();
    assert_eq!(almacen.leer(&nombre).await.unwrap(), None);
    std::fs::remove_dir_all(ruta).unwrap();
}

#[tokio::test]
async fn no_sale_de_su_carpeta() {
    let ruta = carpeta();
    std::fs::create_dir_all(ruta.join("fotos")).unwrap();
    let secreto = ruta.join("00000000-0000-0000-0000-000000000000.png");
    std::fs::write(&secreto, b"secreto").unwrap();
    let almacen = AlmacenEnDisco::new(ruta.join("fotos"));
    for nombre in [
        "../00000000-0000-0000-0000-000000000000.png",
        "..\\00000000-0000-0000-0000-000000000000.png",
        "/etc/passwd",
        "foto.png",
        "00000000-0000-0000-0000-000000000000.svg",
        "",
    ] {
        assert_eq!(almacen.leer(nombre).await.unwrap(), None, "{nombre}");
        almacen.borrar(nombre).await.unwrap();
    }
    assert!(secreto.exists());
    std::fs::remove_dir_all(ruta).unwrap();
}
