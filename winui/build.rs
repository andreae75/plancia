//! Mette l'icona dentro il programma. `plancia.ico` è ricavata da `../data/plancia.svg` (16–256 pixel).

fn main() {
    println!("cargo:rerun-if-changed=plancia.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut risorse = winresource::WindowsResource::new();
    risorse.set_icon("plancia.ico");
    // Il nome che Windows mostra in "Apri con" e in Gestione attività.
    risorse.set("FileDescription", "Plancia");
    risorse.set("ProductName", "Plancia");
    risorse
        .compile()
        .expect("impossibile aggiungere l'icona al programma");
}
