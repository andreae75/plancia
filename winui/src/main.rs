//! Plancia per Windows: la stessa pagina per programma del Mac, costruita dal nucleo,
//! in una finestra WinUI 3. I programmi la aprono con l'ingranaggio (`rustbox::plancia::apri`).

// Nella versione finale niente finestra nera del terminale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(windows)]
mod aggiorna;
#[cfg(windows)]
mod finestra;
#[cfg(windows)]
mod testi;

#[cfg(windows)]
fn main() {
    finestra::avvia();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Questa è la finestra per Windows: sul Mac c'è plancia-macos.");
}
