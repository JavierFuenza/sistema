//! `murta-red`: mantiene `/run/murta/red` al día para la barra.

use std::path::Path;
use std::time::Duration;

use informa_red::netlink::Netlink;
use informa_red::{averiguar, reemplazar};

const DESTINO: &str = "/run/murta/red";
const CADA: Duration = Duration::from_secs(5);

fn main() {
    let mut netlink = None;
    let mut escrito = String::new();
    loop {
        // El módulo del wifi puede cargarse después de partir este servicio.
        if netlink.is_none() {
            netlink = Netlink::abrir().ok();
        }
        let estado = averiguar(Path::new("/"), netlink.as_mut());
        let texto = estado_red::escribir(&estado);
        if texto != escrito {
            match reemplazar(Path::new(DESTINO), &texto) {
                Ok(()) => escrito = texto,
                Err(e) => eprintln!("murta-red: no se pudo escribir {DESTINO}: {e}"),
            }
        }
        std::thread::sleep(CADA);
    }
}
