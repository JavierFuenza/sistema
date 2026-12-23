use paquete::ficha::{leer, Error, Tipo};

const BUENA: &str = r#"
nombre = "solitario"
version = "1.2.0"
tipo = "texto"
ejecutar = "bin/solitario"

[interfaces]
paquete = 1
temas = 1

[limites]
memoria_mb = 16
procesos = 8

[permisos]
red = false
llaves_ssh = false
carpetas = []
"#;

fn cambiar(de: &str, a: &str) -> String {
    assert!(BUENA.contains(de));
    BUENA.replace(de, a)
}

#[test]
fn lee_una_ficha_buena() {
    let f = leer(BUENA).unwrap();
    assert_eq!(f.nombre, "solitario");
    assert_eq!((f.version.mayor, f.version.menor, f.version.parche), (1, 2, 0));
    assert_eq!(f.tipo, Tipo::Texto);
    assert_eq!(f.ejecutar, "bin/solitario");
    assert_eq!(f.interfaces.get("temas"), Some(&1));
    assert_eq!((f.memoria_mb, f.procesos), (16, 8));
    assert!(!f.red && !f.llaves_ssh && f.carpetas.is_empty());
}

#[test]
fn sin_permisos_no_entrega_nada() {
    let texto = BUENA.split("[permisos]").next().unwrap();
    let f = leer(texto).unwrap();
    assert!(!f.red && !f.llaves_ssh && f.carpetas.is_empty());
}

#[test]
fn ignora_campos_que_no_conoce() {
    assert!(leer(&cambiar("tipo = \"texto\"", "tipo = \"texto\"\nautor = \"x\"")).is_ok());
}

#[test]
fn nombra_el_campo_malo() {
    let casos = [
        ("\"solitario\"", "\"Solitario\"", "nombre"),
        ("\"solitario\"", "\"../otro\"", "nombre"),
        ("\"1.2.0\"", "\"1.2\"", "version"),
        ("\"texto\"", "\"audio\"", "tipo"),
        ("\"bin/solitario\"", "\"/bin/sh\"", "ejecutar"),
        ("\"bin/solitario\"", "\"bin/../../sh\"", "ejecutar"),
        ("\"bin/solitario\"", "\"bin//solitario\"", "ejecutar"),
        ("\"bin/solitario\"", "\"./solitario\"", "ejecutar"),
        ("\"bin/solitario\"", "\"bin/a\\u0000\"", "ejecutar"),
        ("\"bin/solitario\"", "\"bin\\\\solitario\"", "ejecutar"),
        ("paquete = 1\n", "", "interfaces"),
        ("memoria_mb = 16", "memoria_mb = 0", "limites"),
        ("memoria_mb = 16", "memoria_mb = 1025", "limites"),
        ("procesos = 8", "procesos = 257", "limites"),
        ("carpetas = []", "carpetas = [\"\"]", "permisos"),
        ("carpetas = []", "carpetas = [\"notas/../..\"]", "permisos"),
        ("carpetas = []", "carpetas = [\"a\\n\"]", "permisos"),
    ];
    for (de, a, campo) in casos {
        assert_eq!(leer(&cambiar(de, a)), Err(Error::Campo(campo)), "{a}");
    }
}

#[test]
fn sin_limites_se_rechaza() {
    assert_eq!(leer(&cambiar("[limites]\nmemoria_mb = 16\nprocesos = 8\n", "")), Err(Error::Formato));
}

#[test]
fn rechaza_basura_y_archivos_enormes() {
    assert_eq!(leer("esto no es toml ="), Err(Error::Formato));
    assert_eq!(leer(&"#".repeat(16385)), Err(Error::DemasiadoGrande));
}
