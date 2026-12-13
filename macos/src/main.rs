//! La Plancia per Mac: una finestra AppKit nativa, come Impostazioni di Sistema. A sinistra
//! i programmi di Rustbox, a destra le impostazioni di quello scelto e il pulsante per
//! aprirlo. Cosa mostrare sta in `plancia-nucleo`; leggere e scrivere i file in `rustbox`.

#[cfg(target_os = "macos")]
mod finestra;

#[cfg(target_os = "macos")]
fn main() {
    finestra::avvia(rustbox::mac::lingua_del_mac("PLANCIA_LINGUA"));
}

#[cfg(not(target_os = "macos"))]
fn main() {
    eprintln!("Questa è la finestra per Mac.");
}
