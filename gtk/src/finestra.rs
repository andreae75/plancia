//! L'applicazione e la sua finestra. A sinistra l'elenco dei programmi (una lista in
//! stile barra laterale), a destra la pagina di quello scelto: icona, nome, «Apri» e le
//! sue impostazioni. Ogni modifica si scrive subito nel file del programma, rileggendolo
//! prima, così le voci che la Plancia non conosce restano com'erano.
//!
//! Se il programma è aperto le impostazioni si vedono ma non si cambiano: alla chiusura
//! il programma riscrive il file con le sue. Un controllo ogni secondo e mezzo se ne
//! accorge e riapre la pagina.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gio, glib};
use crate::aggiorna::{self, Stato};
use plancia_nucleo::{
    COLORI, ICONE, Ini, Lingua, PROGRAMMI, Programma, RICERCHE, Riga, TRASPARENZE, Testo, Tipo, righe, riquadri_di_stiva,
    t,
};

const APP_ID: &str = "io.github.andreae75.Plancia";

/// La finestra e quello che la pagina deve ricordare tra un disegno e l'altro.
struct Pannello {
    lingua: Lingua,
    finestra: gtk::ApplicationWindow,
    lista: gtk::ListBox,
    pagina: gtk::Box,
    scelto: Cell<usize>,
    /// Se il programma della pagina era aperto quando la si è disegnata.
    aperto: Cell<bool>,
    /// I campi dei cookie della pagina, con il numero della loro voce.
    segreti: RefCell<Vec<(usize, gtk::PasswordEntry)>>,
    /// Gli aggiornamenti, dopo il primo controllo.
    voci: RefCell<Vec<aggiorna::Voce>>,
    /// Si sta controllando (`Some(false)`) o compilando (`Some(true)`).
    occupato: Cell<Option<bool>>,
    /// Quando si è controllato l'ultima volta.
    controllato: RefCell<Option<glib::DateTime>>,
    /// Il pallino «versione nuova» di ogni pagina, nell'ordine di `PROGRAMMI`.
    segni: Vec<gtk::Label>,
    /// La pagina di ogni riga della barra laterale; i titoli delle categorie non ne hanno.
    pagine: Vec<Option<usize>>,
}

/// La lingua della Plancia: `PLANCIA_LINGUA` per provarne una al volo, poi quella comune
/// di Rustbox, poi quella del sistema.
fn lingua_iniziale() -> Lingua {
    std::env::var("PLANCIA_LINGUA")
        .ok()
        .and_then(|c| Lingua::da_codice(&c))
        .or_else(rustbox::impostazioni::lingua_comune)
        .unwrap_or_else(|| Lingua::scegli(&glib::language_names()))
}

/// Il nome del comando di un programma: `Rustabile` → `rustabile`.
fn comando(p: &Programma) -> String {
    match p.nome {
        // Il comando `kadarr` e' il servizio (nel container): sul desktop c'e' la sua finestra.
        "Kadarr" => "kadarr-finestra".into(),
        nome => nome.to_lowercase(),
    }
}

/// Il programma è aperto adesso? Si guarda il nome dei processi.
fn aperto(p: &Programma) -> bool {
    if p.comune() {
        return false;
    }
    let nome = comando(p);
    let Ok(processi) = std::fs::read_dir("/proc") else {
        return false;
    };
    processi
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().bytes().all(|b| b.is_ascii_digit()))
        .any(|e| {
            std::fs::read_to_string(e.path().join("comm")).is_ok_and(|c| c.trim() == nome)
        })
}

/// È installato? Cioè sta tra i comandi che si possono lanciare.
fn installato(p: &Programma) -> bool {
    p.comune()
        || std::env::var_os("PATH")
            .is_some_and(|path| std::env::split_paths(&path).any(|d| d.join(comando(p)).is_file()))
}

/// Chi si installa senza `cargo install` ma sa dire la sua versione con `--version`.
const SANNO_LA_VERSIONE: &[&str] = &["ferry"];

/// La versione installata. Si legge dal registro di `cargo install` (in `~/.local` e in
/// `~/.cargo`); i programmi non si avviano, tranne quelli che sanno rispondere a `--version`.
fn versione(p: &Programma) -> Option<String> {
    if p.comune() {
        return None;
    }
    let cmd = comando(p);
    let casa = std::path::PathBuf::from(std::env::var_os("HOME")?);
    for registro in [casa.join(".local/.crates.toml"), casa.join(".cargo/.crates.toml")] {
        let Ok(testo) = std::fs::read_to_string(registro) else {
            continue;
        };
        // "rusttop 0.3.2 (path+file:///…)" = ["rusttop"]
        for riga in testo.lines() {
            let Some((pacchetto, comandi)) = riga.split_once(" = ") else {
                continue;
            };
            if comandi.contains(&format!("\"{cmd}\"")) {
                return pacchetto.trim_matches('"').split(' ').nth(1).map(str::to_string);
            }
        }
    }
    if SANNO_LA_VERSIONE.contains(&cmd.as_str()) && installato(p) {
        let uscita = std::process::Command::new(&cmd).arg("--version").output().ok()?;
        // "ferry 0.2.0"
        return String::from_utf8_lossy(&uscita.stdout).split_whitespace().nth(1).map(str::to_string);
    }
    None
}

/// Un testo piccolo e grigio su una riga: la versione.
fn piccola(testo: &str) -> gtk::Label {
    let e = gtk::Label::new(Some(testo));
    e.add_css_class("dim-label");
    e.add_css_class("caption");
    e
}

/// Il nome dell'icona di un programma nel tema; quella generica se non c'è.
fn nome_icona(p: &Programma) -> &'static str {
    let ricerca = gtk::gdk::Display::default().map(|d| gtk::IconTheme::for_display(&d));
    let cerca = |nome: &'static str| {
        ricerca.as_ref().is_some_and(|t| t.has_icon(nome)).then_some(nome)
    };
    let suo = match p.nome {
        "Rustbox" => APP_ID,
        "Pescatore" => "io.github.andreae75.Pescatore",
        "Retino" => "io.github.andreae75.Retino",
        "Rustabile" => "io.github.andreae75.Rustabile",
        "Portolano" => "io.github.andreae75.Portolano",
        "Rusttop" => "io.github.andreae75.Rusttop",
        "Kadarr" => "io.github.andreae75.Kadarr",
        "Stiva" => "io.github.andreae75.Stiva",
        "Cannocchiale" => "io.github.andreae75.Cannocchiale",
        "Riscontro" => "io.github.andreae75.Riscontro",
        "Periscopio" => "io.github.andreae75.Periscopio",
        "Ambordo" => "io.github.andreae75.Ambordo",
        "Scandaglio" => "io.github.andreae75.Scandaglio",
        "Timone" => "io.github.andreae75.Timone",
        "Ancora" => "io.github.andreae75.Ancora",
        "Clessidra" => "io.github.andreae75.Clessidra",
        "Ferry" => "org.ferry.Ferry",
        _ => "",
    };
    cerca(suo).unwrap_or(if p.comune() {
        "preferences-system-symbolic"
    } else {
        "application-x-executable"
    })
}

/// Le icone dei programmi che su Linux non si installano (e quindi non sono nel tema).
const ICONE_DENTRO: &[(&str, &[u8])] = &[("Ambordo", include_bytes!("../icone/ambordo.svg"))];

/// L'icona scritta dentro la Plancia, disegnata al doppio per gli schermi densi.
fn icona_dentro(p: &Programma, lato: i32) -> Option<gtk::Image> {
    let (_, svg) = ICONE_DENTRO.iter().find(|(n, _)| *n == p.nome)?;
    let flusso = gtk::gio::MemoryInputStream::from_bytes(&gtk::glib::Bytes::from_static(svg));
    let pixbuf =
        gtk::gdk_pixbuf::Pixbuf::from_stream_at_scale(&flusso, lato * 2, lato * 2, true, None::<&gtk::gio::Cancellable>)
            .ok()?;
    #[allow(deprecated)]
    let i = gtk::Image::from_paintable(Some(&gtk::gdk::Texture::for_pixbuf(&pixbuf)));
    i.set_pixel_size(lato);
    Some(i)
}

fn icona(p: &Programma, lato: i32) -> gtk::Image {
    let nome = nome_icona(p);
    if nome == "application-x-executable"
        && let Some(i) = icona_dentro(p, lato)
    {
        return i;
    }
    let i = gtk::Image::from_icon_name(nome);
    i.set_pixel_size(lato);
    i
}

/// Un testo piccolo e grigio che va a capo.
fn spiegazione(testo: &str) -> gtk::Label {
    let e = gtk::Label::new(Some(testo));
    e.set_wrap(true);
    e.set_xalign(0.0);
    e.set_max_width_chars(60);
    e.add_css_class("dim-label");
    e.add_css_class("caption");
    e
}

fn titolo_voce(testo: &str) -> gtk::Label {
    let e = gtk::Label::new(Some(testo));
    e.set_xalign(0.0);
    e.add_css_class("heading");
    e
}

/// Il percorso con `~` al posto della cartella di casa.
fn corto(percorso: &std::path::Path) -> String {
    let tutto = percorso.display().to_string();
    match std::env::var("HOME") {
        Ok(casa) if tutto.starts_with(&casa) => format!("~{}", &tutto[casa.len()..]),
        _ => tutto,
    }
}

/// Il lanciatore (`.desktop`) del programma, se è installato.
fn lanciatore(p: &Programma) -> Option<gio::AppInfo> {
    let id = match p.nome {
        "Ferry" => "org.ferry.Ferry".to_string(),
        nome => format!("io.github.andreae75.{nome}"),
    };
    let id = format!("{id}.desktop");
    gio::AppInfo::all().into_iter().find(|a| a.id().is_some_and(|i| i == id))
}

/// Le estensioni di un tipo di file, dal database dei tipi (`*.cbz` → `.cbz`).
fn estensioni(tipo: &str) -> Vec<String> {
    let mut cartelle = vec![glib::user_data_dir()];
    cartelle.extend(glib::system_data_dirs());
    let mut trovate = Vec::new();
    for c in cartelle {
        let Ok(testo) = std::fs::read_to_string(c.join("mime/globs2")) else { continue };
        // "50:application/vnd.comicbook+zip:*.cbz"
        for riga in testo.lines() {
            let mut parti = riga.splitn(3, ':');
            let (_, Some(t), Some(glob)) = (parti.next(), parti.next(), parti.next()) else { continue };
            let glob = glob.split(':').next().unwrap_or(glob);
            if t == tipo
                && let Some(e) = glob.strip_prefix("*.")
                && !e.contains(['*', '?', '['])
            {
                let e = format!(".{}", e.to_lowercase());
                if !trovate.contains(&e) {
                    trovate.push(e);
                }
            }
        }
    }
    trovate
}

impl Pannello {
    fn tr(&self, testo: Testo) -> &'static str {
        t(testo, self.lingua)
    }

    fn programma(&self) -> &'static Programma {
        &PROGRAMMI[self.scelto.get()]
    }

    /// Scrive una voce del programma della pagina nel suo file, rileggendolo prima.
    /// `false` (e un avviso) se non si è potuto salvare.
    fn scrivi(&self, voce: usize, valore: &str) -> bool {
        let Some(v) = self.programma().voci.get(voce) else { return false };
        self.scrivi_chiave(v.chiave, valore)
    }

    /// Come `scrivi`, per una chiave qualsiasi del programma (i colori dei riquadri).
    fn scrivi_chiave(&self, chiave: &str, valore: &str) -> bool {
        let p = self.programma();
        let mut ini = p.ini();
        if ini.leggi(chiave).unwrap_or("") == valore && ini.percorso().exists() {
            return true;
        }
        ini.scrivi(chiave, valore);
        match ini.salva() {
            Ok(()) => true,
            Err(e) => {
                gtk::AlertDialog::builder()
                    .message(self.tr(Testo::NonSalvato))
                    .detail(format!("{}\n{e}", ini.percorso().display()))
                    .build()
                    .show(Some(&self.finestra));
                false
            }
        }
    }

    /// Le impostazioni di un riquadro di Stiva: colore, trasparenza, icone, cartella, regole.
    fn riquadro_di_stiva(self: &Rc<Self>, ini: &Ini, numero: u32, nome: &str, bloccato: bool) -> gtk::Box {
        let scheda = gtk::Box::new(gtk::Orientation::Vertical, 6);
        scheda.set_margin_top(8);
        let titolo = gtk::Label::new(Some(&format!("{numero} · {nome}")));
        titolo.set_xalign(0.0);
        titolo.add_css_class("heading");
        scheda.append(&titolo);
        let tabella = gtk::Grid::builder().row_spacing(6).column_spacing(12).margin_start(12).build();

        let mut riga = 0;
        let mut etichetta = |testo: Testo| {
            let l = gtk::Label::new(Some(self.tr(testo)));
            l.set_xalign(0.0);
            tabella.attach(&l, 0, riga, 1, 1);
            riga += 1;
            riga - 1
        };

        // I tre menu: il valore scritto nel file e il suo nome.
        let menu = |chiave: String, scelte: &'static [(&'static str, Testo)], predefinito: &str| {
            let nomi: Vec<&str> = scelte.iter().map(|(_, n)| t(*n, self.lingua)).collect();
            let m = gtk::DropDown::from_strings(&nomi);
            let attuale = ini.leggi(&chiave).filter(|c| !c.is_empty()).unwrap_or(predefinito).to_string();
            m.set_selected(scelte.iter().position(|(c, _)| *c == attuale).unwrap_or(0) as u32);
            m.set_sensitive(!bloccato);
            m.set_halign(gtk::Align::Start);
            let s = self.clone();
            m.connect_selected_notify(move |m| {
                if let Some((valore, _)) = scelte.get(m.selected() as usize) {
                    s.scrivi_chiave(&chiave, valore);
                }
            });
            m
        };
        let r = etichetta(Testo::Colore);
        tabella.attach(&menu(format!("colore_{numero}"), COLORI, "auto"), 1, r, 1, 1);
        let r = etichetta(Testo::Trasparenza);
        tabella.attach(&menu(format!("trasparenza_{numero}"), TRASPARENZE, "normale"), 1, r, 1, 1);
        let r = etichetta(Testo::Icone);
        tabella.attach(&menu(format!("icone_{numero}"), ICONE, "normali"), 1, r, 1, 1);

        // La cartella mostrata dal vivo, o nessuna.
        let r = etichetta(Testo::CartellaMostrata);
        let chiave = format!("cartella_{numero}");
        let fila = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let attuale = ini.leggi(&chiave).filter(|c| !c.is_empty()).map(str::to_string);
        let dove = gtk::Label::new(Some(attuale.as_deref().unwrap_or(self.tr(Testo::NessunaCartella))));
        dove.set_xalign(0.0);
        dove.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
        dove.set_max_width_chars(36);
        fila.append(&dove);
        let scegli = gtk::Button::with_label(self.tr(Testo::Scegli));
        scegli.set_sensitive(!bloccato);
        let togli = gtk::Button::with_label(self.tr(Testo::TogliCartella));
        togli.set_sensitive(!bloccato);
        togli.set_visible(attuale.is_some());
        {
            let (s, dove, togli, chiave) = (self.clone(), dove.clone(), togli.clone(), chiave.clone());
            scegli.connect_clicked(move |_| {
                let dialogo = gtk::FileDialog::builder().title(s.tr(Testo::SceltaCartella)).build();
                let (s, dove, togli, chiave) = (s.clone(), dove.clone(), togli.clone(), chiave.clone());
                dialogo.select_folder(Some(&s.finestra.clone()), gio::Cancellable::NONE, move |r| {
                    let Some(cartella) = r.ok().and_then(|f| f.path()) else { return };
                    let testo = cartella.display().to_string();
                    if s.scrivi_chiave(&chiave, &testo) {
                        dove.set_label(&testo);
                        togli.set_visible(true);
                    }
                });
            });
        }
        {
            let (s, dove) = (self.clone(), dove.clone());
            togli.connect_clicked(move |b| {
                if s.scrivi_chiave(&chiave, "") {
                    dove.set_label(s.tr(Testo::NessunaCartella));
                    b.set_visible(false);
                }
            });
        }
        fila.append(&scegli);
        fila.append(&togli);
        tabella.attach(&fila, 1, r, 1, 1);

        // Le regole: si salvano con Invio o lasciando il campo.
        let r = etichetta(Testo::Regole);
        let chiave = format!("regole_{numero}");
        let campo = gtk::Entry::new();
        campo.set_text(ini.leggi(&chiave).unwrap_or(""));
        campo.set_placeholder_text(Some("*.pdf, docx, image/*"));
        campo.set_sensitive(!bloccato);
        campo.set_width_chars(30);
        let salva = {
            let s = self.clone();
            move |c: &gtk::Entry| {
                s.scrivi_chiave(&chiave, c.text().trim());
            }
        };
        campo.connect_activate(salva.clone());
        let fuori = gtk::EventControllerFocus::new();
        {
            let campo = campo.clone();
            fuori.connect_leave(move |_| salva(&campo));
        }
        campo.add_controller(fuori);
        tabella.attach(&campo, 1, r, 1, 1);

        // La ricerca del riquadro intelligente: si scrive, o si parte da un modello.
        let r = etichetta(Testo::Ricerca);
        let chiave = format!("ricerca_{numero}");
        let fila = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let campo = gtk::Entry::new();
        campo.set_text(ini.leggi(&chiave).unwrap_or(""));
        campo.set_placeholder_text(Some("dove=scaricati; giorni=7"));
        campo.set_sensitive(!bloccato);
        campo.set_width_chars(30);
        let salva = {
            let s = self.clone();
            move |c: &gtk::Entry| {
                s.scrivi_chiave(&chiave, c.text().trim());
            }
        };
        campo.connect_activate(salva.clone());
        let fuori = gtk::EventControllerFocus::new();
        {
            let (campo, salva) = (campo.clone(), salva.clone());
            fuori.connect_leave(move |_| salva(&campo));
        }
        campo.add_controller(fuori);
        let mut nomi = vec![self.tr(Testo::RicercaModello)];
        nomi.extend(RICERCHE.iter().map(|(_, n)| t(*n, self.lingua)));
        let modelli = gtk::DropDown::from_strings(&nomi);
        modelli.set_sensitive(!bloccato);
        {
            let campo = campo.clone();
            modelli.connect_selected_notify(move |m| {
                if let Some((testo, _)) = (m.selected() as usize).checked_sub(1).and_then(|i| RICERCHE.get(i)) {
                    campo.set_text(testo);
                    salva(&campo);
                    m.set_selected(0);
                }
            });
        }
        fila.append(&campo);
        fila.append(&modelli);
        tabella.attach(&fila, 1, r, 1, 1);

        scheda.append(&tabella);
        scheda
    }

    /// I cookie scritti nella pagina finiscono nel file (solo se sono cambiati).
    fn salva_segreti(&self) {
        if self.aperto.get() {
            return;
        }
        let campi: Vec<(usize, String)> = self
            .segreti
            .borrow()
            .iter()
            .map(|(n, c)| (*n, c.text().trim().to_string()))
            .collect();
        for (n, valore) in campi {
            self.scrivi(n, &valore);
        }
    }

    /// Lancia il programma della pagina.
    fn apri(&self) {
        let p = self.programma();
        if p.comune() {
            return;
        }
        if let Ok(app) = gio::AppInfo::create_from_commandline(
            comando(p),
            None,
            gio::AppInfoCreateFlags::NONE,
        ) {
            let _ = app.launch(&[], None::<&gio::AppLaunchContext>);
        }
    }

    /// Mostra il file delle impostazioni nel gestore dei file.
    fn mostra_file(&self) {
        let file = self.programma().ini().percorso().to_path_buf();
        if file.exists() {
            gtk::FileLauncher::new(Some(&gio::File::for_path(&file))).open_containing_folder(
                Some(&self.finestra),
                gio::Cancellable::NONE,
                |_| {},
            );
        } else if let Some(cartella) = file.parent() {
            gtk::FileLauncher::new(Some(&gio::File::for_path(cartella))).launch(
                Some(&self.finestra),
                gio::Cancellable::NONE,
                |_| {},
            );
        }
    }

    /// Il programma di Rustbox con questo comando, per nome e icona. La Plancia sta
    /// nella pagina di Rustbox.
    fn di_comando(comando: &str) -> Option<&'static Programma> {
        PROGRAMMI
            .iter()
            .find(|p| if comando == "plancia" { p.comune() } else { !p.comune() && self::comando(p) == comando })
    }

    fn nome_di(v: &aggiorna::Voce) -> &str {
        match v.comando.as_str() {
            "plancia" => "Plancia",
            c => Self::di_comando(c).map_or(c, |p| p.nome),
        }
    }

    /// Il programma ha bisogno di un'occhiata: una versione nuova, un errore, un salto.
    fn da_guardare(v: &aggiorna::Voce) -> bool {
        v.stato != Stato::Aggiornato
    }

    /// L'aggiornamento che riguarda il programma `p`, se c'è.
    fn voce_di(&self, p: &Programma) -> Option<aggiorna::Voce> {
        let cmd = if p.comune() { "plancia".to_string() } else { comando(p) };
        self.voci.borrow().iter().find(|v| v.comando == cmd).cloned()
    }

    /// Avvia un controllo (`None`) o un aggiornamento (`Some`) su un altro thread; alla fine
    /// aggiorna i segni nella barra e ridisegna la pagina, se la riguarda.
    fn lancia(self: &Rc<Self>, da_aggiornare: Option<Vec<aggiorna::Voce>>) {
        if self.occupato.get().is_some() {
            return;
        }
        self.occupato.set(Some(da_aggiornare.is_some()));
        if self.programma().comune() || da_aggiornare.is_some() {
            self.disegna();
        }
        let s = self.clone();
        glib::spawn_future_local(async move {
            let lavoro = gio::spawn_blocking(move || match da_aggiornare {
                None => aggiorna::controlla(),
                Some(voci) => voci.into_iter().map(aggiorna::aggiorna).collect(),
            });
            let nuove = lavoro.await.unwrap_or_default();
            {
                let mut voci = s.voci.borrow_mut();
                for v in nuove {
                    match voci.iter_mut().find(|a| a.comando == v.comando) {
                        Some(a) => *a = v,
                        None => voci.push(v),
                    }
                }
            }
            s.occupato.set(None);
            s.controllato.replace(glib::DateTime::now_local().ok());
            s.segna();
            let p = s.programma();
            if p.comune() || s.voce_di(p).is_some_and(|v| Self::da_guardare(&v)) {
                s.disegna();
            }
        });
    }

    /// Il pallino nella barra laterale accanto a chi ha una versione nuova.
    fn segna(&self) {
        let voci = self.voci.borrow();
        for (i, p) in PROGRAMMI.iter().enumerate() {
            let nuovo = voci.iter().any(|v| {
                v.stato == Stato::DaAggiornare && Self::di_comando(&v.comando).is_some_and(|q| std::ptr::eq(q, p))
            });
            if let Some(l) = self.segni.get(i) {
                l.set_visible(nuovo);
            }
        }
    }

    /// Una riga con l'icona, il nome, cosa succede e, se serve, «Aggiorna».
    fn riga_aggiornamento(self: &Rc<Self>, v: &aggiorna::Voce, con_nome: bool) -> gtk::Box {
        let fila = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        if con_nome {
            fila.append(&match Self::di_comando(&v.comando) {
                Some(p) => icona(p, 32),
                None => {
                    let i = gtk::Image::from_icon_name("application-x-executable");
                    i.set_pixel_size(32);
                    i
                }
            });
        }
        let testi = gtk::Box::new(gtk::Orientation::Vertical, 2);
        testi.set_hexpand(true);
        testi.set_valign(gtk::Align::Center);
        if con_nome {
            let nome = gtk::Label::new(Some(Self::nome_di(v)));
            nome.set_xalign(0.0);
            testi.append(&nome);
        }
        let stato = self.tr(match v.stato {
            Stato::Aggiornato => Testo::Aggiornato,
            Stato::DaAggiornare => Testo::Disponibile,
            Stato::AppenaAggiornato => Testo::AppenaAggiornato,
            Stato::Saltato => Testo::SaltatoModifiche,
            Stato::Errore => Testo::NonRiuscito,
        });
        let mut riga = match v.stato {
            Stato::DaAggiornare if !v.github.is_empty() && v.github != v.installata => {
                format!("{stato}: {} → {}", v.installata, v.github)
            }
            Stato::DaAggiornare => stato.to_string(),
            _ => format!("{stato} · {}", v.installata),
        };
        if v.nuove > 0 && v.stato == Stato::DaAggiornare {
            riga.push_str(&format!(" · {}", self.tr(Testo::NuoveModifiche).replace("{}", &v.nuove.to_string())));
        }
        let l = if con_nome { piccola(&riga) } else { gtk::Label::new(Some(&riga)) };
        l.set_xalign(0.0);
        l.set_wrap(true);
        match v.stato {
            Stato::Errore => l.add_css_class("error"),
            Stato::AppenaAggiornato => l.add_css_class("success"),
            _ => {}
        }
        testi.append(&l);
        if v.stato == Stato::AppenaAggiornato && v.comando == "plancia" {
            testi.append(&spiegazione(self.tr(Testo::RiapriPlancia)));
        }
        fila.append(&testi);
        if v.stato == Stato::DaAggiornare {
            let b = gtk::Button::with_label(self.tr(Testo::Aggiorna));
            b.set_valign(gtk::Align::Center);
            b.set_sensitive(self.occupato.get().is_none());
            let (s, v) = (self.clone(), v.clone());
            b.connect_clicked(move |_| s.lancia(Some(vec![v.clone()])));
            fila.append(&b);
        } else if v.stato == Stato::Errore {
            let b = gtk::Button::with_label(self.tr(Testo::MostraRegistro));
            b.add_css_class("flat");
            b.set_valign(gtk::Align::Center);
            let f = self.finestra.clone();
            b.connect_clicked(move |_| {
                gtk::FileLauncher::new(Some(&gio::File::for_path(aggiorna::registro())))
                    .launch(Some(&f), gio::Cancellable::NONE, |_| {});
            });
            fila.append(&b);
        }
        fila
    }

    /// Nella pagina di un programma: la riga del suo aggiornamento, se ce n'è uno.
    fn aggiornamento_del_programma(self: &Rc<Self>, p: &Programma) {
        let Some(v) = self.voce_di(p).filter(|v| Self::da_guardare(v)) else { return };
        let riquadro = gtk::Frame::new(None);
        let fila = self.riga_aggiornamento(&v, false);
        fila.set_margin_top(8);
        fila.set_margin_bottom(8);
        fila.set_margin_start(12);
        fila.set_margin_end(8);
        riquadro.set_child(Some(&fila));
        self.pagina.append(&riquadro);
    }

    /// Nella pagina di Rustbox: lo stato degli aggiornamenti e chi ha bisogno di qualcosa.
    fn aggiornamenti(self: &Rc<Self>) {
        let gruppo = gtk::Box::new(gtk::Orientation::Vertical, 6);
        gruppo.set_margin_top(8);
        let testa = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let titolo = titolo_voce(self.tr(Testo::Aggiornamenti));
        titolo.set_hexpand(true);
        testa.append(&titolo);
        let occupato = self.occupato.get();
        if occupato.is_some() {
            let giro = gtk::Spinner::new();
            giro.start();
            testa.append(&giro);
        }
        let controlla = gtk::Button::from_icon_name("view-refresh-symbolic");
        controlla.add_css_class("flat");
        controlla.set_tooltip_text(Some(self.tr(Testo::Controlla)));
        controlla.set_sensitive(occupato.is_none());
        let s = self.clone();
        controlla.connect_clicked(move |_| s.lancia(None));
        testa.append(&controlla);
        gruppo.append(&testa);

        let voci: Vec<_> = self.voci.borrow().iter().filter(|v| Self::da_guardare(v)).cloned().collect();
        let quanti = voci.iter().filter(|v| v.stato == Stato::DaAggiornare).count();
        let ora = self.controllato.borrow().as_ref().and_then(|d| d.format("%H:%M").ok()).map(|o| o.to_string());
        let riassunto = match (occupato, &ora) {
            (Some(true), _) => self.tr(Testo::Compilo).to_string(),
            (Some(false), _) => self.tr(Testo::ControlloInCorso).to_string(),
            (None, None) => self.tr(Testo::AggiornamentiSpiegazioneQui).to_string(),
            (None, Some(ora)) if quanti == 0 && voci.is_empty() => {
                self.tr(Testo::TuttoAggiornato).replace("{}", ora)
            }
            (None, Some(ora)) => format!(
                "{} · {}",
                self.tr(Testo::DaAggiornareQuanti).replace("{}", &quanti.to_string()),
                self.tr(Testo::ControllatoAlle).replace("{}", ora)
            ),
        };
        gruppo.append(&spiegazione(&riassunto));

        if !voci.is_empty() {
            let elenco = gtk::ListBox::new();
            elenco.set_selection_mode(gtk::SelectionMode::None);
            elenco.add_css_class("rich-list");
            for v in &voci {
                let fila = self.riga_aggiornamento(v, true);
                fila.set_margin_top(4);
                fila.set_margin_bottom(4);
                elenco.append(&fila);
            }
            let riquadro = gtk::Frame::new(None);
            riquadro.set_child(Some(&elenco));
            gruppo.append(&riquadro);
        }
        if quanti > 1 {
            let tutto = gtk::Button::with_label(self.tr(Testo::AggiornaTutto));
            tutto.add_css_class("suggested-action");
            tutto.set_halign(gtk::Align::End);
            tutto.set_sensitive(occupato.is_none());
            let s = self.clone();
            let lista: Vec<_> = voci.into_iter().filter(|v| v.stato == Stato::DaAggiornare).collect();
            tutto.connect_clicked(move |_| s.lancia(Some(lista.clone())));
            gruppo.append(&tutto);
        }
        self.pagina.append(&gruppo);
    }

    /// I tipi di file che il programma sa aprire (dal suo lanciatore): quali si aprono
    /// già con lui e, per gli altri, «Associa le estensioni».
    fn associazioni(self: &Rc<Self>, p: &Programma) {
        let Some(app) = lanciatore(p) else { return };
        let tipi: Vec<String> = app.supported_types().iter().map(|t| t.to_string()).collect();
        if tipi.is_empty() {
            return;
        }
        let gruppo = gtk::Box::new(gtk::Orientation::Vertical, 4);
        gruppo.append(&titolo_voce(self.tr(Testo::FileCheApre)));
        let suo = app.id().map(|i| i.to_string());
        let mut altrui = Vec::new();
        for t in &tipi {
            let ora = gio::AppInfo::default_for_type(t, false);
            if ora.as_ref().and_then(|a| a.id()).map(|i| i.to_string()) != suo {
                altrui.push((t.clone(), ora.map(|a| a.display_name().to_string())));
            }
        }
        // Le estensioni, una volta sola anche se più tipi le condividono.
        let mut tutte: Vec<String> = Vec::new();
        for t in &tipi {
            for e in estensioni(t) {
                if !tutte.contains(&e) {
                    tutte.push(e);
                }
            }
        }
        if !tutte.is_empty() {
            let l = gtk::Label::new(Some(&tutte.join("  ")));
            l.set_xalign(0.0);
            l.set_wrap(true);
            l.set_max_width_chars(60);
            l.add_css_class("monospace");
            gruppo.append(&l);
        }
        if altrui.is_empty() {
            gruppo.append(&spiegazione(&self.tr(Testo::TuttiAssociati).replace("{}", p.nome)));
        } else {
            // Più nomi dello stesso tipo (application/x-cbz e vnd.comicbook+zip) fanno una riga sola.
            let mut viste: Vec<String> = Vec::new();
            for (t, chi) in &altrui {
                let descrizione = gio::content_type_get_description(t).to_string();
                if viste.contains(&descrizione) {
                    continue;
                }
                viste.push(descrizione.clone());
                let ora = match chi {
                    Some(nome) => self.tr(Testo::ApreConAltro).replace("{}", nome),
                    None => self.tr(Testo::NessunProgramma).to_string(),
                };
                let e: Vec<String> = altrui
                    .iter()
                    .filter(|(a, _)| gio::content_type_get_description(a) == descrizione)
                    .flat_map(|(a, _)| estensioni(a))
                    .fold(Vec::new(), |mut v, x| {
                        if !v.contains(&x) {
                            v.push(x);
                        }
                        v
                    });
                let e = if e.is_empty() { String::new() } else { format!(" ({})", e.join(" ")) };
                let l = spiegazione(&format!("{descrizione}{e}: {ora}"));
                l.remove_css_class("dim-label");
                l.add_css_class("warning");
                gruppo.append(&l);
            }
            let associa = gtk::Button::with_label(self.tr(Testo::AssociaEstensioni));
            associa.set_halign(gtk::Align::Start);
            associa.add_css_class("suggested-action");
            associa.set_margin_top(4);
            let s = self.clone();
            associa.connect_clicked(move |_| {
                for t in &tipi {
                    if let Err(e) = app.set_as_default_for_type(t) {
                        gtk::AlertDialog::builder()
                            .message(s.tr(Testo::NonSalvato))
                            .detail(format!("{t}\n{e}"))
                            .build()
                            .show(Some(&s.finestra));
                        break;
                    }
                }
                s.disegna();
            });
            gruppo.append(&associa);
            gruppo.append(&spiegazione(&self.tr(Testo::AssociaSpiegazione).replace("{}", p.nome)));
        }
        self.pagina.append(&gruppo);
    }

    /// Passa alla pagina `n` (per le scorciatoie Ctrl+1…).
    fn vai(&self, n: usize) {
        let Some(i) = self.pagine.iter().position(|p| *p == Some(n)) else { return };
        if let Some(riga) = self.lista.row_at_index(i as i32) {
            self.lista.select_row(Some(&riga));
        }
    }

    fn disegna(self: &Rc<Self>) {
        let p = self.programma();
        while let Some(figlio) = self.pagina.first_child() {
            self.pagina.remove(&figlio);
        }
        self.segreti.borrow_mut().clear();
        let aperto_ora = aperto(p);
        self.aperto.set(aperto_ora);
        // Chi rilegge da solo le impostazioni si cambia anche mentre è aperto.
        let bloccato = aperto_ora && !p.dal_vivo();
        let installato = installato(p);

        // In cima: icona, nome, cosa fa, «Apri».
        let testa = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        testa.append(&icona(p, 64));
        let nomi = gtk::Box::new(gtk::Orientation::Vertical, 2);
        nomi.set_hexpand(true);
        nomi.set_valign(gtk::Align::Center);
        let nome = gtk::Label::new(Some(p.nome));
        nome.set_xalign(0.0);
        nome.add_css_class("title-2");
        let titolo = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        titolo.set_baseline_position(gtk::BaselinePosition::Center);
        titolo.append(&nome);
        if let Some(v) = versione(p) {
            let v = piccola(&v);
            v.set_valign(gtk::Align::Baseline);
            nome.set_valign(gtk::Align::Baseline);
            titolo.append(&v);
        }
        nomi.append(&titolo);
        nomi.append(&spiegazione(t(p.descrizione, self.lingua)));
        testa.append(&nomi);
        if !p.comune() {
            let apri = gtk::Button::with_label(self.tr(Testo::Apri));
            apri.set_valign(gtk::Align::Center);
            apri.set_sensitive(installato);
            let s = self.clone();
            apri.connect_clicked(move |_| s.apri());
            testa.append(&apri);
        }
        self.pagina.append(&testa);
        if !p.comune() {
            self.aggiornamento_del_programma(p);
        }

        if !installato {
            self.pagina.append(&spiegazione(self.tr(Testo::NonInstallatoQui)));
        } else if !p.comune() {
            self.associazioni(p);
        }
        if bloccato && !p.voci.is_empty() {
            let avviso = gtk::Label::new(Some(&self.tr(Testo::Aperto).replace("{}", p.nome)));
            avviso.set_wrap(true);
            avviso.set_xalign(0.0);
            avviso.set_max_width_chars(60);
            avviso.add_css_class("warning");
            self.pagina.append(&avviso);
        }

        // Le impostazioni, lette adesso dal file.
        let ini = p.ini();
        if p.voci.is_empty() {
            let l = gtk::Label::new(Some(self.tr(Testo::NessunaImpostazioneQui)));
            l.set_wrap(true);
            l.set_xalign(0.0);
            l.set_max_width_chars(60);
            self.pagina.append(&l);
        }
        for (n, v) in p.voci.iter().enumerate() {
            let gruppo = gtk::Box::new(gtk::Orientation::Vertical, 4);
            match v.tipo {
                Tipo::Spunta => {
                    let c = gtk::CheckButton::with_label(t(v.titolo, self.lingua));
                    c.set_active(v.spuntata(&ini));
                    c.set_sensitive(!bloccato);
                    let s = self.clone();
                    c.connect_toggled(move |c| {
                        s.scrivi(n, if c.is_active() { "true" } else { "false" });
                    });
                    gruppo.append(&c);
                }
                Tipo::Scelta(voci) => {
                    gruppo.append(&titolo_voce(t(v.titolo, self.lingua)));
                    let nomi: Vec<&str> = voci.iter().map(|(_, nome)| t(*nome, self.lingua)).collect();
                    let menu = gtk::DropDown::from_strings(&nomi);
                    let attuale = v.valore(&ini);
                    menu.set_selected(voci.iter().position(|(c, _)| *c == attuale).unwrap_or(0) as u32);
                    menu.set_sensitive(!bloccato);
                    menu.set_halign(gtk::Align::Start);
                    let s = self.clone();
                    menu.connect_selected_notify(move |m| {
                        if let Some((valore, _)) = voci.get(m.selected() as usize) {
                            s.scrivi(n, valore);
                        }
                    });
                    gruppo.append(&menu);
                }
                Tipo::Cartella => {
                    gruppo.append(&titolo_voce(t(v.titolo, self.lingua)));
                    let fila = gtk::Box::new(gtk::Orientation::Horizontal, 8);
                    let cartella = v.valore(&ini);
                    let etichetta = gtk::Label::new(Some(&cartella));
                    etichetta.set_xalign(0.0);
                    etichetta.set_hexpand(true);
                    etichetta.set_selectable(true);
                    etichetta.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
                    etichetta.set_tooltip_text(Some(&cartella));
                    fila.append(&etichetta);
                    let scegli = gtk::Button::with_label(self.tr(Testo::Scegli));
                    scegli.set_sensitive(!bloccato);
                    let (s, e) = (self.clone(), etichetta.clone());
                    scegli.connect_clicked(move |_| {
                        let dialogo = gtk::FileDialog::builder()
                            .title(s.tr(Testo::SceltaCartella))
                            .build();
                        let (s, e) = (s.clone(), e.clone());
                        dialogo.select_folder(Some(&s.finestra.clone()), gio::Cancellable::NONE, move |r| {
                            let Some(cartella) = r.ok().and_then(|f| f.path()) else { return };
                            let testo = cartella.display().to_string();
                            if s.scrivi(n, &testo) {
                                e.set_label(&testo);
                                e.set_tooltip_text(Some(&testo));
                            }
                        });
                    });
                    fila.append(&scegli);
                    gruppo.append(&fila);
                }
                Tipo::Segreto => {
                    gruppo.append(&titolo_voce(t(v.titolo, self.lingua)));
                    let campo = gtk::PasswordEntry::new();
                    campo.set_text(ini.leggi(v.chiave).unwrap_or(""));
                    campo.set_sensitive(!bloccato);
                    campo.set_size_request(380, -1);
                    campo.set_halign(gtk::Align::Start);
                    let s = self.clone();
                    campo.connect_activate(move |_| s.salva_segreti());
                    // Uscendo dal campo il cookie si salva.
                    let fuori = gtk::EventControllerFocus::new();
                    let s = self.clone();
                    fuori.connect_leave(move |_| s.salva_segreti());
                    campo.add_controller(fuori);
                    gruppo.append(&campo);
                    self.segreti.borrow_mut().push((n, campo));
                }
                Tipo::Riquadro => {
                    gruppo.append(&titolo_voce(t(v.titolo, self.lingua)));
                    let riquadri = riquadri_di_stiva();
                    let mut nomi = vec![self.tr(Testo::NessunRiquadro).to_string()];
                    nomi.extend(riquadri.iter().map(|(_, nome)| nome.clone()));
                    let nomi: Vec<&str> = nomi.iter().map(String::as_str).collect();
                    let menu = gtk::DropDown::from_strings(&nomi);
                    let attuale = v.valore(&ini);
                    let scelto = riquadri.iter().position(|(numero, _)| numero.to_string() == attuale);
                    menu.set_selected(scelto.map_or(0, |i| i + 1) as u32);
                    menu.set_sensitive(!bloccato);
                    menu.set_halign(gtk::Align::Start);
                    let s = self.clone();
                    menu.connect_selected_notify(move |m| {
                        let valore = match m.selected() as usize {
                            0 => String::new(),
                            i => riquadri.get(i - 1).map(|r| r.0.to_string()).unwrap_or_default(),
                        };
                        s.scrivi(n, &valore);
                    });
                    gruppo.append(&menu);
                }
                Tipo::Scritta => {
                    gruppo.append(&titolo_voce(t(v.titolo, self.lingua)));
                    let campo = gtk::Entry::new();
                    campo.set_text(&v.valore(&ini));
                    campo.set_sensitive(!bloccato);
                    campo.set_size_request(380, -1);
                    campo.set_halign(gtk::Align::Start);
                    let s = self.clone();
                    campo.connect_activate(move |c| {
                        s.scrivi(n, c.text().trim());
                    });
                    let fuori = gtk::EventControllerFocus::new();
                    let (s, c) = (self.clone(), campo.clone());
                    fuori.connect_leave(move |_| {
                        s.scrivi(n, c.text().trim());
                    });
                    campo.add_controller(fuori);
                    gruppo.append(&campo);
                }
                Tipo::Riquadri => {
                    gruppo.append(&titolo_voce(t(v.titolo, self.lingua)));
                    for (numero, nome) in riquadri_di_stiva() {
                        gruppo.append(&self.riquadro_di_stiva(&ini, numero, &nome, bloccato));
                    }
                    gruppo.append(&spiegazione(self.tr(Testo::RicercaSpiegazione)));
                }
            }
            if let Some(sp) = v.spiegazione {
                gruppo.append(&spiegazione(t(sp, self.lingua)));
            }
            self.pagina.append(&gruppo);
        }

        if p.comune() {
            self.aggiornamenti();
        }

        // In fondo: dove sta il file.
        if ini.percorso().exists() {
            let fila = gtk::Box::new(gtk::Orientation::Horizontal, 8);
            fila.set_margin_top(4);
            let mostra = gtk::Button::from_icon_name("folder-symbolic");
            mostra.set_label(self.tr(Testo::MostraFile));
            let s = self.clone();
            mostra.connect_clicked(move |_| s.mostra_file());
            fila.append(&mostra);
            let nota = gtk::Label::new(Some(&corto(ini.percorso())));
            nota.add_css_class("dim-label");
            nota.add_css_class("caption");
            nota.set_ellipsize(gtk::pango::EllipsizeMode::Middle);
            fila.append(&nota);
            self.pagina.append(&fila);
        }
    }
}

fn costruisci(app: &gtk::Application) {
    let lingua = lingua_iniziale();
    if let Some(schermo) = gtk::gdk::Display::default() {
        let css = gtk::CssProvider::new();
        css.load_from_string(
            ".plancia-nuovo { color: #3584e4; } \
             .navigation-sidebar > row.plancia-titolo, .navigation-sidebar > row.plancia-titolo:hover { background: none; }",
        );
        gtk::style_context_add_provider_for_display(&schermo, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
    }

    // La barra laterale.
    let lista = gtk::ListBox::new();
    lista.add_css_class("navigation-sidebar");
    let mut segni = Vec::new();
    let mut file = Vec::new();
    for p in PROGRAMMI {
        let riga = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        riga.set_margin_top(4);
        riga.set_margin_bottom(4);
        riga.append(&icona(p, 28));
        let nome = gtk::Label::new(Some(p.nome));
        riga.append(&nome);
        if let Some(v) = versione(p) {
            riga.append(&piccola(&v));
        }
        // Acceso quando c'è una versione nuova.
        let segno = gtk::Label::new(Some("●"));
        segno.add_css_class("plancia-nuovo");
        segno.add_css_class("caption");
        segno.set_hexpand(true);
        segno.set_halign(gtk::Align::End);
        segno.set_tooltip_text(Some(t(Testo::Disponibile, lingua)));
        segno.set_visible(false);
        riga.append(&segno);
        segni.push(segno);
        file.push(riga);
    }
    // Prima Rustbox, poi ogni categoria con il suo titolo, che non si sceglie.
    let mut pagine = Vec::new();
    for r in righe() {
        match r {
            Riga::Titolo(c) => {
                let titolo = gtk::Label::new(Some(t(c.nome(), lingua)));
                titolo.add_css_class("dim-label");
                titolo.add_css_class("caption-heading");
                titolo.set_halign(gtk::Align::Start);
                titolo.set_margin_top(10);
                titolo.set_margin_bottom(2);
                let riga = gtk::ListBoxRow::new();
                riga.set_child(Some(&titolo));
                riga.set_selectable(false);
                riga.set_activatable(false);
                riga.set_can_focus(false);
                riga.add_css_class("plancia-titolo");
                lista.append(&riga);
                pagine.push(None);
            }
            Riga::Pagina(n) => {
                lista.append(&file[n]);
                pagine.push(Some(n));
            }
        }
    }
    let barra = gtk::ScrolledWindow::new();
    barra.set_child(Some(&lista));
    barra.set_hscrollbar_policy(gtk::PolicyType::Never);
    barra.set_size_request(200, -1);

    // La pagina, che scorre se è lunga.
    let pagina = gtk::Box::new(gtk::Orientation::Vertical, 14);
    pagina.set_margin_top(20);
    pagina.set_margin_bottom(20);
    pagina.set_margin_start(24);
    pagina.set_margin_end(24);
    let scorrimento = gtk::ScrolledWindow::new();
    scorrimento.set_child(Some(&pagina));
    scorrimento.set_hexpand(true);
    scorrimento.set_hscrollbar_policy(gtk::PolicyType::Never);

    let tutto = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    tutto.append(&barra);
    tutto.append(&gtk::Separator::new(gtk::Orientation::Vertical));
    tutto.append(&scorrimento);

    let finestra = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Plancia")
        .default_width(760)
        .default_height(520)
        .child(&tutto)
        .build();

    // Titolo con sottotitolo nella barra della finestra.
    let titolo = gtk::Label::new(Some("Plancia"));
    titolo.add_css_class("title");
    let sotto = gtk::Label::new(Some(t(Testo::Sottotitolo, lingua)));
    sotto.add_css_class("subtitle");
    let titoli = gtk::Box::new(gtk::Orientation::Vertical, 0);
    titoli.set_valign(gtk::Align::Center);
    titoli.append(&titolo);
    titoli.append(&sotto);
    let intestazione = gtk::HeaderBar::new();
    intestazione.set_title_widget(Some(&titoli));
    finestra.set_titlebar(Some(&intestazione));

    let pannello = Rc::new(Pannello {
        lingua,
        finestra: finestra.clone(),
        lista: lista.clone(),
        pagina,
        scelto: Cell::new(0),
        aperto: Cell::new(false),
        segreti: RefCell::new(Vec::new()),
        voci: RefCell::new(Vec::new()),
        occupato: Cell::new(None),
        controllato: RefCell::new(None),
        segni,
        pagine,
    });

    let s = pannello.clone();
    lista.connect_row_selected(move |_, riga| {
        let Some(riga) = riga else { return };
        s.salva_segreti();
        let Some(Some(n)) = s.pagine.get(riga.index() as usize).copied() else { return };
        s.scelto.set(n);
        s.disegna();
    });

    // Scorciatoie: Ctrl+1…Ctrl+9 passano da una pagina all'altra, Ctrl+O apre il programma.
    let vai = gio::SimpleAction::new("vai", Some(glib::VariantTy::INT32));
    let s = pannello.clone();
    vai.connect_activate(move |_, v| {
        if let Some(n) = v.and_then(|v| v.get::<i32>()) {
            s.vai(n as usize);
        }
    });
    finestra.add_action(&vai);
    let apri = gio::SimpleAction::new("apri", None);
    let s = pannello.clone();
    apri.connect_activate(move |_, _| s.apri());
    finestra.add_action(&apri);
    app.set_accels_for_action("win.apri", &["<Control>o"]);
    // Nell'ordine della barra, come sul Mac; dopo la nona pagina i tasti sono finiti.
    for (i, n) in pannello.pagine.iter().flatten().take(9).enumerate() {
        app.set_accels_for_action(&format!("win.vai({n})"), &[&format!("<Control>{}", i + 1)]);
    }

    // Se il programma della pagina si è aperto o chiuso, la si ridisegna.
    let s = Rc::downgrade(&pannello);
    glib::timeout_add_local(Duration::from_millis(1500), move || {
        let Some(s) = s.upgrade() else { return glib::ControlFlow::Break };
        if aperto(s.programma()) != s.aperto.get() {
            s.disegna();
        }
        glib::ControlFlow::Continue
    });

    let s = pannello.clone();
    finestra.connect_close_request(move |_| {
        s.salva_segreti();
        glib::Propagation::Proceed
    });

    pannello.vai(0);
    // Il controllo degli aggiornamenti parte da solo, in sottofondo.
    pannello.lancia(None);
    finestra.present();
}

pub fn avvia() -> glib::ExitCode {
    // `--pagina retino`: l'ingranaggio dei programmi apre la Plancia alla loro pagina.
    // GTK non conosce l'opzione: la si legge qui e a GTK si passa solo il nome.
    let argomenti: Vec<String> = std::env::args().collect();
    let pagina = argomenti.iter().position(|a| a == "--pagina").and_then(|i| argomenti.get(i + 1).cloned());
    let app = gtk::Application::builder().application_id(APP_ID).build();
    app.connect_activate(move |app| {
        if let Some(f) = app.active_window() {
            f.present();
            return;
        }
        costruisci(app);
        if let Some(n) = pagina.as_deref().and_then(|c| PROGRAMMI.iter().position(|p| p.cartella == c))
            && let Some(f) = app.active_window()
        {
            let _ = f.activate_action("win.vai", Some(&(n as i32).to_variant()));
        }
    });
    app.run_with_args(&argomenti[..1.min(argomenti.len())])
}
