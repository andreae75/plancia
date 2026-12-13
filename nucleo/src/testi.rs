//! I testi della Plancia nelle sei lingue di Rustbox: italiano, inglese, tedesco,
//! spagnolo, francese, portoghese. `{}` nei testi è il nome del programma.

use rustbox::Lingua;

macro_rules! testi {
    ($($nome:ident => [$it:expr, $en:expr, $de:expr, $es:expr, $fr:expr, $pt:expr $(,)?],)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        pub enum Testo { $($nome,)* }

        /// Tutti i testi, per le prove.
        #[allow(dead_code)]
        pub const TUTTI: &[Testo] = &[$(Testo::$nome,)*];

        /// Il testo nella lingua `l`.
        pub fn t(testo: Testo, l: Lingua) -> &'static str {
            let tutte: [&'static str; 6] = match testo { $(Testo::$nome => [$it, $en, $de, $es, $fr, $pt],)* };
            tutte[match l {
                Lingua::It => 0,
                Lingua::En => 1,
                Lingua::De => 2,
                Lingua::Es => 3,
                Lingua::Fr => 4,
                Lingua::Pt => 5,
            }]
        }
    };
}

testi! {
    Sottotitolo => [
        "Le impostazioni dei programmi di Rustbox",
        "Settings for the Rustbox apps",
        "Einstellungen der Rustbox-Programme",
        "Ajustes de los programas de Rustbox",
        "Réglages des programmes Rustbox",
        "Definições dos programas do Rustbox",
    ],
    Apri => ["Apri", "Open", "Öffnen", "Abrir", "Ouvrir", "Abrir"],
    ApriProgramma => [
        "Apri il programma",
        "Open the App",
        "Programm öffnen",
        "Abrir el programa",
        "Ouvrir le programme",
        "Abrir o programa",
    ],
    MostraFile => [
        "Mostra il file",
        "Show the File",
        "Datei zeigen",
        "Mostrar el archivo",
        "Afficher le fichier",
        "Mostrar o ficheiro",
    ],
    Scegli => ["Scegli…", "Choose…", "Auswählen…", "Elegir…", "Choisir…", "Escolher…"],
    NonInstallato => [
        "Non è installato in Applicazioni › Rustbox.",
        "Not installed in Applications › Rustbox.",
        "Nicht in Programme › Rustbox installiert.",
        "No está instalado en Aplicaciones › Rustbox.",
        "Pas installé dans Applications › Rustbox.",
        "Não está instalado em Aplicações › Rustbox.",
    ],
    NonInstallatoQui => [
        "Non è installato: non lo trovo tra i programmi di questo computer.",
        "Not installed: it is not among this computer's programs.",
        "Nicht installiert: Es ist nicht unter den Programmen dieses Computers.",
        "No está instalado: no aparece entre los programas de este equipo.",
        "Pas installé : il ne figure pas parmi les programmes de cet ordinateur.",
        "Não está instalado: não aparece entre os programas deste computador.",
    ],
    NessunaImpostazioneQui => [
        "Per ora non ha impostazioni da scegliere: parla la lingua del sistema.",
        "It has no settings to choose yet: it speaks the system's language.",
        "Es hat noch keine Einstellungen: Es spricht die Sprache des Systems.",
        "Por ahora no tiene ajustes: habla el idioma del sistema.",
        "Il n'a pas encore de réglages : il parle la langue du système.",
        "Por agora não tem definições: fala a língua do sistema.",
    ],
    Aperto => [
        "{} è aperto: chiudilo per cambiare le impostazioni, altrimenti alla chiusura rimette le sue.",
        "{} is open: quit it to change its settings, or it will put back its own when it quits.",
        "{} ist geöffnet: Beende es, um die Einstellungen zu ändern, sonst schreibt es beim Beenden seine eigenen zurück.",
        "{} está abierto: ciérralo para cambiar los ajustes; si no, al cerrarse vuelve a poner los suyos.",
        "{} est ouvert : quittez-le pour modifier ses réglages, sinon il remettra les siens en se fermant.",
        "O {} está aberto: fecha-o para mudar as definições, senão ao fechar volta a pôr as suas.",
    ],
    NessunaImpostazione => [
        "Per ora non ha impostazioni da scegliere: parla la lingua del Mac.",
        "It has no settings to choose yet: it speaks the Mac's language.",
        "Es hat noch keine Einstellungen: Es spricht die Sprache des Mac.",
        "Por ahora no tiene ajustes: habla el idioma del Mac.",
        "Il n'a pas encore de réglages : il parle la langue du Mac.",
        "Por agora não tem definições: fala a língua do Mac.",
    ],
    NonSalvato => [
        "Non riesco a salvare le impostazioni",
        "Couldn't save the settings",
        "Die Einstellungen konnten nicht gespeichert werden",
        "No se pudieron guardar los ajustes",
        "Impossible d'enregistrer les réglages",
        "Não foi possível guardar as definições",
    ],

    DescrizioneRustbox => [
        "Le impostazioni comuni a tutti i programmi.",
        "Settings shared by all the apps.",
        "Einstellungen für alle Programme.",
        "Ajustes comunes a todos los programas.",
        "Réglages communs à tous les programmes.",
        "Definições comuns a todos os programas.",
    ],
    LinguaComuneSpiegazione => [
        "Vale per tutti i programmi, dalla prossima volta che si aprono. Pescatore e Retino per ora sono in italiano: seguono la lingua solo nei menu.",
        "Applies to all the apps the next time they open. Pescatore and Retino are in Italian for now: only their menus follow it.",
        "Gilt für alle Programme ab dem nächsten Start. Pescatore und Retino sind vorerst italienisch: Nur die Menüs folgen ihr.",
        "Vale para todos los programas desde la próxima vez que se abran. Pescatore y Retino de momento están en italiano: solo los menús la siguen.",
        "S'applique à tous les programmes à leur prochaine ouverture. Pescatore et Retino sont pour l'instant en italien : seuls leurs menus la suivent.",
        "Vale para todos os programas a partir da próxima abertura. O Pescatore e o Retino por agora estão em italiano: só os menus a seguem.",
    ],
    DescrizionePescatore => [
        "Scarica gallerie di immagini.",
        "Downloads image galleries.",
        "Lädt Bildergalerien herunter.",
        "Descarga galerías de imágenes.",
        "Télécharge des galeries d'images.",
        "Descarrega galerias de imagens.",
    ],
    DescrizioneRetino => [
        "Legge i fumetti (CBZ, CBR e cartelle di immagini).",
        "Reads comics (CBZ, CBR and image folders).",
        "Liest Comics (CBZ, CBR und Bilderordner).",
        "Lee cómics (CBZ, CBR y carpetas de imágenes).",
        "Lit les bandes dessinées (CBZ, CBR et dossiers d'images).",
        "Lê banda desenhada (CBZ, CBR e pastas de imagens).",
    ],
    DescrizioneRustabile => [
        "Ascolta la musica e la radio.",
        "Plays music and radio.",
        "Spielt Musik und Radio.",
        "Reproduce música y radio.",
        "Joue de la musique et la radio.",
        "Toca música e rádio.",
    ],
    DescrizioneFerry => [
        "Copia e sposta file e cartelle.",
        "Copies and moves files and folders.",
        "Kopiert und verschiebt Dateien und Ordner.",
        "Copia y mueve archivos y carpetas.",
        "Copie et déplace fichiers et dossiers.",
        "Copia e move ficheiros e pastas.",
    ],
    DescrizionePortolano => [
        "Mostra i documenti Markdown impaginati come un libro.",
        "Shows Markdown documents laid out like a book.",
        "Zeigt Markdown-Dokumente wie ein Buch gesetzt.",
        "Muestra documentos Markdown maquetados como un libro.",
        "Affiche les documents Markdown mis en page comme un livre.",
        "Mostra documentos Markdown paginados como um livro.",
    ],

    CartellaSalvataggio => [
        "Cartella di salvataggio",
        "Download folder",
        "Speicherordner",
        "Carpeta de descarga",
        "Dossier de téléchargement",
        "Pasta de transferência",
    ],
    SceltaCartella => [
        "Dove salvare le gallerie",
        "Where to save the galleries",
        "Wo die Galerien gespeichert werden",
        "Dónde guardar las galerías",
        "Où enregistrer les galeries",
        "Onde guardar as galerias",
    ],
    Formato => ["Formato", "Format", "Format", "Formato", "Format", "Formato"],
    FormatoAutomatico => ["Automatico", "Automatic", "Automatisch", "Automático", "Automatique", "Automático"],
    FormatoCartella => [
        "Una cartella",
        "A folder",
        "Ein Ordner",
        "Una carpeta",
        "Un dossier",
        "Uma pasta",
    ],
    FormatoCbr => ["Un file CBR", "A CBR file", "Eine CBR-Datei", "Un archivo CBR", "Un fichier CBR", "Um ficheiro CBR"],
    FormatoSpiegazione => [
        "Automatico: ogni sito sceglie il suo, una cartella o un file CBR.",
        "Automatic: each site picks its own, a folder or a CBR file.",
        "Automatisch: Jede Seite wählt selbst, Ordner oder CBR-Datei.",
        "Automático: cada sitio elige el suyo, carpeta o archivo CBR.",
        "Automatique : chaque site choisit, dossier ou fichier CBR.",
        "Automático: cada site escolhe o seu, pasta ou ficheiro CBR.",
    ],
    PrimoPiano => [
        "Sempre in primo piano",
        "Always on top",
        "Immer im Vordergrund",
        "Siempre visible",
        "Toujours au premier plan",
        "Sempre visível",
    ],
    PrimoPianoSpiegazione => [
        "La finestra resta sopra le altre.",
        "The window stays above the others.",
        "Das Fenster bleibt über den anderen.",
        "La ventana queda encima de las demás.",
        "La fenêtre reste au-dessus des autres.",
        "A janela fica por cima das outras.",
    ],
    Cookie => [
        "Cookie del sito (facoltativo)",
        "Site cookie (optional)",
        "Cookie der Website (optional)",
        "Cookie del sitio (opcional)",
        "Cookie du site (facultatif)",
        "Cookie do site (opcional)",
    ],
    CookieSpiegazioneQui => [
        "Resta solo su questo computer, nel file delle impostazioni. Si salva con Invio o passando a un altro campo.",
        "It stays on this computer only, in the settings file. Saved with Enter or when you leave the field.",
        "Bleibt nur auf diesem Computer, in der Einstellungsdatei. Gespeichert mit Eingabe oder beim Verlassen des Felds.",
        "Se queda solo en este equipo, en el archivo de ajustes. Se guarda con Intro o al salir del campo.",
        "Il reste sur cet ordinateur, dans le fichier de réglages. Enregistré avec Entrée ou en quittant le champ.",
        "Fica só neste computador, no ficheiro de definições. Guarda-se com Enter ou ao sair do campo.",
    ],
    CookieSpiegazione => [
        "Resta solo in questo Mac, nel file delle impostazioni. Si salva con Invio o passando a un altro campo.",
        "It stays on this Mac only, in the settings file. Saved with Return or when you leave the field.",
        "Bleibt nur auf diesem Mac, in der Einstellungsdatei. Gespeichert mit Eingabe oder beim Verlassen des Felds.",
        "Se queda solo en este Mac, en el archivo de ajustes. Se guarda con Intro o al salir del campo.",
        "Il reste sur ce Mac, dans le fichier de réglages. Enregistré avec Entrée ou en quittant le champ.",
        "Fica só neste Mac, no ficheiro de definições. Guarda-se com Enter ou ao sair do campo.",
    ],

    TrascinaSuona => [
        "I file trascinati suonano subito",
        "Dropped files play right away",
        "Gezogene Dateien sofort abspielen",
        "Los archivos arrastrados suenan enseguida",
        "Les fichiers déposés jouent tout de suite",
        "Os ficheiros arrastados tocam logo",
    ],
    TrascinaSuonaSpiegazione => [
        "Altrimenti vanno in fondo alla playlist.",
        "Otherwise they go to the end of the playlist.",
        "Sonst kommen sie ans Ende der Wiedergabeliste.",
        "Si no, van al final de la lista.",
        "Sinon ils vont à la fin de la liste.",
        "Caso contrário vão para o fim da lista.",
    ],
    Riprendi => [
        "Riprendi da dove eri",
        "Resume where you left off",
        "Dort weitermachen, wo du warst",
        "Seguir donde lo dejaste",
        "Reprendre là où vous étiez",
        "Retomar onde ficou",
    ],
    RiprendiSpiegazione => [
        "Alla riapertura ritrova playlist, brano e punto.",
        "On reopening, finds the playlist, track and position again.",
        "Beim Öffnen sind Liste, Titel und Stelle wieder da.",
        "Al abrir recupera la lista, la pista y el punto.",
        "À la réouverture, retrouve liste, morceau et position.",
        "Ao reabrir encontra a lista, a faixa e o ponto.",
    ],
    Casuale => ["Ordine casuale", "Shuffle", "Zufällige Reihenfolge", "Orden aleatorio", "Lecture aléatoire", "Ordem aleatória"],
    Ripeti => ["Ripeti la playlist", "Repeat the playlist", "Liste wiederholen", "Repetir la lista", "Répéter la liste", "Repetir a lista"],
    Lingua => ["Lingua", "Language", "Sprache", "Idioma", "Langue", "Língua"],
    LinguaDelSistema => ["Quella del Mac", "The Mac's", "Die des Mac", "La del Mac", "Celle du Mac", "A do Mac"],
    LinguaDelSistemaQui => ["Quella del sistema", "The system's", "Die des Systems", "La del sistema", "Celle du système", "A do sistema"],
    Italiano => ["Italiano", "Italiano", "Italiano", "Italiano", "Italiano", "Italiano"],
    Inglese => ["English", "English", "English", "English", "English", "English"],
    Tedesco => ["Deutsch", "Deutsch", "Deutsch", "Deutsch", "Deutsch", "Deutsch"],
    Spagnolo => ["Español", "Español", "Español", "Español", "Español", "Español"],
    Francese => ["Français", "Français", "Français", "Français", "Français", "Français"],
    Portoghese => ["Português", "Português", "Português", "Português", "Português", "Português"],
}
