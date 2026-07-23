#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    guardiano_eu::run().expect("errore durante l'avvio di Guardiano EU");
}
