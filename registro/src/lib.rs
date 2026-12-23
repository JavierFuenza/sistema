use std::collections::VecDeque;

/// Registro de líneas de texto con tamaño máximo en bytes.
/// Cada línea ocupa sus bytes más 1.
pub struct Registro {
    max_bytes: usize,
    lineas: VecDeque<String>,
    usado: usize,
}

impl Registro {
    pub fn nuevo(max_bytes: usize) -> Self {
        Registro {
            max_bytes,
            lineas: VecDeque::new(),
            usado: 0,
        }
    }

    pub fn agregar(&mut self, texto: &str) {
        if self.max_bytes == 0 {
            return;
        }
        for linea in texto.lines() {
            let recortada = recortar(linea, self.max_bytes - 1);
            if recortada.is_empty() {
                continue;
            }
            let costo = recortada.len() + 1;
            while self.usado + costo > self.max_bytes {
                match self.lineas.pop_front() {
                    Some(vieja) => self.usado -= vieja.len() + 1,
                    None => break,
                }
            }
            self.usado += costo;
            self.lineas.push_back(recortada.to_string());
        }
    }

    /// De la línea más antigua a la más nueva.
    pub fn lineas(&self) -> Vec<&str> {
        self.lineas.iter().map(String::as_str).collect()
    }

    pub fn usado(&self) -> usize {
        self.usado
    }
}

/// Corta `s` a como mucho `max` bytes, sin partir un carácter.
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
