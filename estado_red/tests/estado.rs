use estado_red::{escribir, leer, Error, Estado};

fn wifi(nombre: &str, senal: u8) -> Estado { Estado::Wifi { nombre: nombre.into(), senal } }

#[test]
fn ida_y_vuelta() {
    for e in [Estado::Desconectado, Estado::Cable, wifi("Mi red = 5G", 70)] {
        assert_eq!(leer(&escribir(&e)), Ok(e));
    }
}

#[test]
fn el_texto_es_este() {
    assert_eq!(escribir(&wifi("casa", 70)), "version=1\ntipo=wifi\nsenal=70\nnombre=casa\n");
    assert_eq!(escribir(&Estado::Cable), "version=1\ntipo=cable\n");
}

#[test]
fn un_nombre_raro_no_inyecta_lineas() {
    let t = escribir(&wifi("a\ntipo=cable", 200));
    assert_eq!(leer(&t), Ok(wifi("a?tipo=cable", 100)));
}

#[test]
fn recorta_el_nombre_sin_partir_letras() {
    let t = escribir(&wifi(&"ñ".repeat(20), 1));
    assert_eq!(leer(&t), Ok(wifi(&"ñ".repeat(16), 1)));
}

#[test]
fn ignora_campos_nuevos() {
    assert_eq!(leer("version=1\nvpn=si\ntipo=cable\n"), Ok(Estado::Cable));
}

#[test]
fn rechaza_lo_malo() {
    assert_eq!(leer(""), Err(Error::Formato));
    assert_eq!(leer("version=2\ntipo=cable\n"), Err(Error::Version));
    assert_eq!(leer("version=1\ntipo=wifi\nsenal=101\nnombre=a\n"), Err(Error::Formato));
    assert_eq!(leer("version=1\ntipo=wifi\nsenal=5\n"), Err(Error::Formato));
    assert_eq!(leer(&"x".repeat(513)), Err(Error::DemasiadoGrande));
}
