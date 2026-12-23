use registro::Registro;

#[test]
fn guarda_en_orden_y_cuenta_los_bytes() {
    let mut r = Registro::nuevo(100);
    r.agregar("uno");
    r.agregar("dos");
    assert_eq!(r.lineas(), ["uno", "dos"]);
    assert_eq!(r.usado(), 8);
}

#[test]
fn borra_las_mas_antiguas() {
    let mut r = Registro::nuevo(8);
    for l in ["uno", "dos", "tres"] {
        r.agregar(l);
    }
    assert_eq!(r.lineas(), ["tres"]);
    assert_eq!(r.usado(), 5);
}

#[test]
fn separa_los_saltos_de_linea() {
    let mut r = Registro::nuevo(100);
    r.agregar("a\nb\n");
    assert_eq!(r.lineas(), ["a", "b"]);
}

#[test]
fn recorta_una_linea_demasiado_larga_sin_partir_letras() {
    let mut r = Registro::nuevo(4);
    r.agregar("abñd");
    assert_eq!(r.lineas(), ["ab"]);
}

#[test]
fn nunca_pasa_el_maximo() {
    let mut r = Registro::nuevo(64);
    for i in 0..1000 {
        r.agregar(&"ñ".repeat(i % 50));
        assert!(r.usado() <= 64);
    }
}

#[test]
fn con_tamano_cero_no_guarda_nada() {
    let mut r = Registro::nuevo(0);
    r.agregar("x");
    r.agregar("");
    assert!(r.lineas().is_empty());
    assert_eq!(r.usado(), 0);
}
