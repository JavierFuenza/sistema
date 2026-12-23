#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    pub mayor: u32,
    pub menor: u32,
    pub parche: u32,
}

fn numero(parte: &str) -> Option<u32> {
    if parte.is_empty() || !parte.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if parte.len() > 1 && parte.starts_with('0') {
        return None;
    }
    parte.parse::<u32>().ok()
}

/// Lee una versión con la forma `mayor.menor.parche`. Cualquier otra entrada devuelve `None`.
pub fn leer(s: &str) -> Option<Version> {
    let mut partes = s.split('.');
    let mayor = numero(partes.next()?)?;
    let menor = numero(partes.next()?)?;
    let parche = numero(partes.next()?)?;
    if partes.next().is_some() {
        return None;
    }
    Some(Version { mayor, menor, parche })
}
