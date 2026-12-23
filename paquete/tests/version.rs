use paquete::version::{leer, Version};

fn v(mayor: u32, menor: u32, parche: u32) -> Version { Version { mayor, menor, parche } }

#[test]
fn lee_tres_numeros() {
    assert_eq!(leer("1.2.0"), Some(v(1, 2, 0)));
    assert_eq!(leer("0.0.0"), Some(v(0, 0, 0)));
}

#[test]
fn compara_por_numero_y_no_por_texto() {
    assert!(leer("1.10.0") > leer("1.9.0"));
    assert!(leer("2.0.0") > leer("1.99.99"));
    assert!(leer("1.0.1") > leer("1.0.0"));
}

#[test]
fn rechaza_lo_mal_escrito() {
    for mala in ["", "1", "1.2", "1.2.3.4", "1..3", "1.2.x", "v1.2.3", " 1.2.3", "1.2.3 ",
                 "+1.2.3", "-1.2.3", "01.2.3", "1.02.3", "4294967296.0.0"] {
        assert_eq!(leer(mala), None, "{mala:?}");
    }
}
