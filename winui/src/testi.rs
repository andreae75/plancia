//! I testi che ha solo la finestra di Windows; quelli dei programmi stanno nel nucleo.

use rustbox::{Lingua, lingua};

#[derive(Clone, Copy)]
pub enum Testo {
    ProgrammiPredefiniti,
    ProgrammiPredefinitiSpiegazione,
    CartellaProgrammi,
    ApriCartella,
    NonNellaCartella,
}

pub fn tw(testo: Testo) -> &'static str {
    let tutte: [&str; 6] = match testo {
        Testo::ProgrammiPredefiniti => [
            "Programmi predefiniti",
            "Default apps",
            "Standard-Apps",
            "Aplicaciones predeterminadas",
            "Applications par défaut",
            "Aplicações predefinidas",
        ],
        Testo::ProgrammiPredefinitiSpiegazione => [
            "Quale programma apre CBR, CBZ, PDF, Markdown e musica: si sceglie da Windows.",
            "Which app opens CBR, CBZ, PDF, Markdown and music: chosen in Windows.",
            "Welches Programm CBR, CBZ, PDF, Markdown und Musik öffnet: wird in Windows gewählt.",
            "Qué programa abre CBR, CBZ, PDF, Markdown y música: se elige en Windows.",
            "Quelle application ouvre CBR, CBZ, PDF, Markdown et musique : à choisir dans Windows.",
            "Que aplicação abre CBR, CBZ, PDF, Markdown e música: escolhe-se no Windows.",
        ],
        Testo::CartellaProgrammi => [
            "Cartella dei programmi",
            "Programs folder",
            "Programmordner",
            "Carpeta de los programas",
            "Dossier des programmes",
            "Pasta dos programas",
        ],
        Testo::ApriCartella => [
            "Apri la cartella",
            "Open the folder",
            "Ordner öffnen",
            "Abrir la carpeta",
            "Ouvrir le dossier",
            "Abrir a pasta",
        ],
        Testo::NonNellaCartella => [
            "Non è nella cartella di Plancia.",
            "Not in Plancia's folder.",
            "Nicht im Ordner von Plancia.",
            "No está en la carpeta de Plancia.",
            "Absent du dossier de Plancia.",
            "Não está na pasta da Plancia.",
        ],
    };
    tutte[match lingua() {
        Lingua::It => 0,
        Lingua::En => 1,
        Lingua::De => 2,
        Lingua::Es => 3,
        Lingua::Fr => 4,
        Lingua::Pt => 5,
    }]
}
