use brillo::{bajar, con_bateria, subir};

#[test]
fn sube_y_baja_de_a_un_decimo() {
    assert_eq!(subir(50, 100), 60);
    assert_eq!(bajar(50, 100), 40);
    assert_eq!(subir(0, 15), 2);
    assert_eq!(bajar(10, 15), 8);
}

#[test]
fn no_pasa_el_maximo_ni_apaga_la_pantalla() {
    assert_eq!(subir(95, 100), 100);
    assert_eq!(bajar(5, 100), 1);
    assert_eq!(bajar(0, 100), 1);
    assert_eq!(subir(200, 100), 100);
    assert_eq!(bajar(200, 100), 100);
}

#[test]
fn con_bateria_solo_baja() {
    assert_eq!(con_bateria(100, 100, 40), 40);
    assert_eq!(con_bateria(20, 100, 40), 20);
    assert_eq!(con_bateria(8, 8, 0), 1);
    assert_eq!(con_bateria(50, 100, 200), 50);
}

#[test]
fn valores_extremos() {
    let m = u32::MAX;
    assert_eq!(subir(m, m), m);
    assert_eq!(con_bateria(m, m, 100), m);
    assert_eq!(subir(5, 0), 0);
    assert_eq!(bajar(5, 0), 0);
    assert_eq!(con_bateria(5, 0, 50), 0);
}
