//! La Plancia per Linux: una finestra GTK4, come Impostazioni di sistema. A sinistra i
//! programmi di Rustbox, a destra le impostazioni di quello scelto e il pulsante per
//! aprirlo. Cosa mostrare sta in `plancia-nucleo`; leggere e scrivere i file in `rustbox`.

#[cfg(target_os = "linux")]
mod aggiorna;
#[cfg(target_os = "linux")]
mod finestra;

#[cfg(target_os = "linux")]
fn main() -> gtk::glib::ExitCode {
    finestra::avvia()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Questa è la finestra per Linux.");
}
