#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Estado {
    Desconectado,
    Cable,
    Wifi { nombre: String, senal: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Formato,
    Version,
    DemasiadoGrande,
}

const MAX_TEXTO: usize = 512;
const MAX_NOMBRE: usize = 32;

/// Escribe el estado como líneas `clave=valor`.
pub fn escribir(estado: &Estado) -> String {
    let mut out = String::from("version=1\n");
    match estado {
        Estado::Desconectado => out.push_str("tipo=nada\n"),
        Estado::Cable => out.push_str("tipo=cable\n"),
        Estado::Wifi { nombre, senal } => {
            out.push_str("tipo=wifi\n");
            out.push_str(&format!("senal={}\n", (*senal).min(100)));
            out.push_str(&format!("nombre={}\n", limpiar_nombre(nombre)));
        }
    }
    out
}

/// Lee el texto con el estado. Revisa en orden: tamaño, versión, tipo.
pub fn leer(texto: &str) -> Result<Estado, Error> {
    if texto.len() > MAX_TEXTO {
        return Err(Error::DemasiadoGrande);
    }

    // Si una clave se repite, vale la primera. Las claves desconocidas
    // y las líneas sin `=` se ignoran.
    let mut version: Option<&str> = None;
    let mut tipo: Option<&str> = None;
    let mut senal: Option<&str> = None;
    let mut nombre: Option<&str> = None;
    for linea in texto.lines() {
        let Some((clave, valor)) = linea.split_once('=') else {
            continue;
        };
        let campo = match clave {
            "version" => &mut version,
            "tipo" => &mut tipo,
            "senal" => &mut senal,
            "nombre" => &mut nombre,
            _ => continue,
        };
        if campo.is_none() {
            *campo = Some(valor);
        }
    }

    let version = version.ok_or(Error::Formato)?;
    if version != "1" {
        return Err(Error::Version);
    }

    match tipo.ok_or(Error::Formato)? {
        "nada" => Ok(Estado::Desconectado),
        "cable" => Ok(Estado::Cable),
        "wifi" => {
            let senal: u8 = senal
                .ok_or(Error::Formato)?
                .parse()
                .map_err(|_| Error::Formato)?;
            if senal > 100 {
                return Err(Error::Formato);
            }
            let nombre = nombre.ok_or(Error::Formato)?;
            Ok(Estado::Wifi {
                nombre: limpiar_nombre(nombre),
                senal,
            })
        }
        _ => Err(Error::Formato),
    }
}

/// Cambia los caracteres de control por `?` y corta a 32 bytes
/// sin partir un carácter.
fn limpiar_nombre(nombre: &str) -> String {
    let sin_control: String = nombre
        .chars()
        .map(|c| if c.is_control() { '?' } else { c })
        .collect();
    recortar(&sin_control, MAX_NOMBRE).to_string()
}

fn recortar(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut fin = max;
    while !s.is_char_boundary(fin) {
        fin -= 1;
    }
    &s[..fin]
}
