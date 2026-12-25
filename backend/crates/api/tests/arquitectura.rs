use std::process::Command;

use serde_json::Value;

const PERMITIDAS: [(&str, &[&str]); 4] = [
    ("domain", &[]),
    ("application", &["domain"]),
    ("infrastructure", &["application", "domain"]),
    ("api", &["application", "domain", "infrastructure"]),
];

#[test]
fn las_dependencias_apuntan_hacia_adentro() {
    let salida = Command::new(env!("CARGO"))
        .args(["metadata", "--format-version", "1", "--no-deps"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("no se pudo ejecutar cargo metadata");
    assert!(salida.status.success());
    let meta: Value = serde_json::from_slice(&salida.stdout).unwrap();
    let paquetes = meta["packages"].as_array().unwrap();

    for (nombre, permitidas) in PERMITIDAS {
        let paquete = paquetes
            .iter()
            .find(|p| p["name"] == nombre)
            .unwrap_or_else(|| panic!("falta el crate {nombre}"));
        for dependencia in paquete["dependencies"].as_array().unwrap() {
            // `kind` nulo = dependencia normal; las de pruebas no cuentan.
            if !dependencia["kind"].is_null() {
                continue;
            }
            let usada = dependencia["name"].as_str().unwrap();
            assert!(nombre != "domain", "domain no admite dependencias: {usada}");
            if dependencia["path"].is_string() {
                assert!(
                    permitidas.contains(&usada),
                    "{nombre} no puede depender de {usada}"
                );
            }
        }
    }
}
