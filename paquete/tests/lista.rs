use paquete::lista::{aceptar, Error};

fn entrada(nombre: &str, suma: &str) -> String {
    format!("[[paquete]]\nnombre = \"{nombre}\"\nversion = \"1.2.0\"\ntamano = 2048\nsha256 = \"{suma}\"\nsistema_minimo = \"0.1.0\"\n")
}
fn suma() -> String { "a1".repeat(32) }

#[test]
fn acepta_una_lista_nueva() {
    let texto = format!("numero = 7\n{}", entrada("solitario", &suma()));
    let l = aceptar(&texto, 6).unwrap();
    assert_eq!(l.numero, 7);
    assert_eq!(l.paquetes.len(), 1);
    assert_eq!(l.paquetes[0].nombre, "solitario");
    assert_eq!(l.paquetes[0].tamano, 2048);
}

#[test]
fn la_misma_lista_se_puede_revisar_otra_vez() {
    assert!(aceptar("numero = 7\n", 7).is_ok());
}

#[test]
fn rechaza_una_lista_mas_antigua() {
    assert_eq!(aceptar("numero = 6\n", 7), Err(Error::Antigua));
}

#[test]
fn rechaza_nombres_repetidos() {
    let e = entrada("editor", &suma());
    assert_eq!(aceptar(&format!("numero = 1\n{e}{e}"), 0), Err(Error::Repetido));
}

#[test]
fn rechaza_nombres_peligrosos() {
    for malo in ["", "../editor", "Editor", "-editor"] {
        let texto = format!("numero = 1\n{}", entrada(malo, &suma()));
        assert_eq!(aceptar(&texto, 0), Err(Error::Campo("nombre")), "{malo:?}");
    }
}

#[test]
fn rechaza_sumas_mal_escritas() {
    for mala in ["abc".to_string(), "A1".repeat(32), "g1".repeat(32)] {
        let texto = format!("numero = 1\n{}", entrada("editor", &mala));
        assert_eq!(aceptar(&texto, 0), Err(Error::Campo("sha256")), "{mala}");
    }
}

#[test]
fn rechaza_basura_y_archivos_enormes() {
    assert_eq!(aceptar("numero = -1", 0), Err(Error::Formato));
    assert_eq!(aceptar(&"#".repeat(262_145), 0), Err(Error::DemasiadoGrande));
}
