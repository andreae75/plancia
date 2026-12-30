//! La finestra: a sinistra l'elenco del nucleo (Rustbox e i programmi), a destra la pagina
//! scelta con l'icona grande, il pulsante per aprire il programma e le sue voci.
//! Ogni scelta si scrive subito nel file del programma: si rilegge prima e si cambia
//! solo quella riga (`rustbox::impostazioni::Ini`).

use std::path::PathBuf;
use std::time::Duration;

use plancia_nucleo::{Categoria, PROGRAMMI, Programma, Riga, Testo, Tipo, righe, t};
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_reactor::*;

use crate::aggiorna::{self, Stato, Voce};
use crate::testi::{self, tw};

#[derive(Clone)]
enum Messaggio {
    Pagina(Option<String>),
    /// Programma, voce, valore: si scrive subito.
    Imposta(usize, usize, String),
    Sfoglia(usize, usize),
    Scelta(usize, usize, Option<PathBuf>),
    Avvia(usize),
    MostraFile(usize),
    ApriCartella,
    ProgrammiPredefiniti,
    Pronta,
    /// Controlla gli aggiornamenti, senza toccare niente.
    Controlla,
    /// Aggiorna un programma, o tutti.
    Aggiorna(Option<String>),
    Controllato(Result<Vec<Voce>, String>),
    /// Ogni due secondi: quali programmi sono aperti.
    Giro,
    Niente,
}

struct Plancia {
    pagina: usize,
    errore: Option<String>,
    /// Per ogni programma: è aperto adesso?
    aperti: Vec<bool>,
    /// Gli aggiornamenti, dopo il primo controllo.
    voci: Vec<Voce>,
    /// Lo script sta lavorando: `true` se compila.
    occupato: Option<bool>,
}

/// La cartella di Plancia, dove stanno anche gli altri programmi.
fn cartella() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(PathBuf::from))
        .unwrap_or_default()
}

fn eseguibile(p: &Programma) -> PathBuf {
    cartella().join(format!("{}.exe", p.nome))
}

fn icona_di(p: &Programma) -> &'static [u8] {
    match p.cartella {
        "pescatore" => include_bytes!("../icone/pescatore.png"),
        "retino" => include_bytes!("../icone/retino.png"),
        "periscopio" => include_bytes!("../icone/periscopio.png"),
        "portolano" => include_bytes!("../icone/portolano.png"),
        "cannocchiale" => include_bytes!("../icone/cannocchiale.png"),
        "riscontro" => include_bytes!("../icone/riscontro.png"),
        "ferry" => include_bytes!("../icone/ferry.png"),
        "rustabile" => include_bytes!("../icone/rustabile.png"),
        "ambordo" => include_bytes!("../icone/ambordo.png"),
        _ => include_bytes!("../icone/plancia.png"),
    }
}

fn icona(byte: &'static [u8], lato: f64) -> Image {
    Image::new()
        .source_data(EncodedImage::new(byte.to_vec()))
        .width(lato)
        .height(lato)
}

fn l() -> rustbox::Lingua {
    rustbox::lingua()
}

/// Quali programmi sono aperti, dai nomi dei processi. Un programma aperto, chiudendosi,
/// riscrive il suo file con le sue impostazioni: finché è aperto la sua pagina si blocca.
fn aperti() -> Vec<bool> {
    let mut nomi = Vec::new();
    unsafe {
        if let Ok(foto) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) {
            let mut voce = PROCESSENTRY32W {
                dwSize: size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut ancora = Process32FirstW(foto, &mut voce).is_ok();
            while ancora {
                let n = voce.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
                nomi.push(String::from_utf16_lossy(&voce.szExeFile[..n]).to_lowercase());
                ancora = Process32NextW(foto, &mut voce).is_ok();
            }
            let _ = CloseHandle(foto);
        }
    }
    PROGRAMMI
        .iter()
        .map(|p| !p.comune() && nomi.contains(&format!("{}.exe", p.nome.to_lowercase())))
        .collect()
}

impl Plancia {
    fn giro(contesto: &ComponentContext<Self>) {
        contesto.spawn_background(|_| {
            std::thread::sleep(Duration::from_secs(2));
            Messaggio::Giro
        });
    }

    fn riga(titolo: &str, spiegazione: Option<&str>, controllo: View) -> View {
        let spiegazione: View = match spiegazione {
            Some(s) => TextBlock::new()
                .text(s)
                .font_size(12.0)
                .opacity(0.7)
                .text_wrapping(TextWrapping::Wrap)
                .into(),
            None => View::empty(),
        };
        Border::new()
            .border_thickness(Thickness::new(0.0, 1.0, 0.0, 0.0))
            .border_brush(ThemeBrush::CardStroke)
            .padding(Thickness::new(0.0, 12.0, 0.0, 12.0))
            .content(
                Grid::new()
                    .columns([GridLength::STAR, GridLength::Auto])
                    .column_spacing(16.0)
                    .children((
                        StackPanel::new()
                            .vertical_alignment(VerticalAlignment::Center)
                            .children((
                                TextBlock::new()
                                    .text(titolo)
                                    .text_wrapping(TextWrapping::Wrap),
                                spiegazione,
                            )),
                        Border::new()
                            .grid_column(1)
                            .vertical_alignment(VerticalAlignment::Center)
                            .content(controllo),
                    )),
            )
            .into()
    }

    /// Il controllo di una voce, dal suo tipo.
    fn controllo(vista: &mut ViewContext<Self>, n: usize, i: usize, attivo: bool) -> View {
        let p = &PROGRAMMI[n];
        let v = &p.voci[i];
        let ini = p.ini();
        match v.tipo {
            // Le voci di Stiva e di Kadarr ci sono solo su Linux, come sul Mac.
            Tipo::Riquadro | Tipo::Riquadri | Tipo::Scritta => TextBlock::new().into(),
            Tipo::Spunta => {
                // WinUI scrive «On/Off» nella lingua di Windows: lo nascondiamo stringendo
                // l'interruttore e scriviamo «Sì/No» nella lingua di Rustbox.
                let si = v.spuntata(&ini);
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(12.0)
                    .children((
                        TextBlock::new()
                            .text(t(if si { Testo::Si } else { Testo::No }, l()))
                            .vertical_alignment(VerticalAlignment::Center),
                        ToggleSwitch::new()
                            .is_on(si)
                            .is_enabled(attivo)
                            .min_width(0.0)
                            .width(44.0)
                            .on_toggled(vista.callback(move |si: bool| {
                                Messaggio::Imposta(n, i, si.to_string())
                            })),
                    ))
                    .into()
            }
            Tipo::Scelta(scelte) => {
                let attuale = v.valore(&ini);
                ComboBox::new()
                    .items_source(
                        scelte
                            .iter()
                            .map(|(_, nome)| t(*nome, l()).to_string())
                            .collect::<Vec<_>>(),
                    )
                    .selected_index(scelte.iter().position(|(c, _)| *c == attuale).unwrap_or(0))
                    .is_enabled(attivo)
                    .min_width(200.0)
                    .on_selection_changed(vista.callback(move |s: Option<usize>| match s {
                        Some(s) => Messaggio::Imposta(n, i, scelte[s].0.to_string()),
                        None => Messaggio::Niente,
                    }))
                    .into()
            }
            Tipo::Cartella => StackPanel::new()
                .orientation(Orientation::Horizontal)
                .spacing(12.0)
                .children((
                    TextBlock::new()
                        .text(v.valore(&ini))
                        .max_width(280.0)
                        .text_trimming(TextTrimming::CharacterEllipsis)
                        .vertical_alignment(VerticalAlignment::Center),
                    Button::new()
                        .is_enabled(attivo)
                        .on_click(vista.message(Messaggio::Sfoglia(n, i)))
                        .content(t(Testo::Scegli, l())),
                ))
                .into(),
            Tipo::Segreto => PasswordBox::new()
                .password(ini.leggi(v.chiave).unwrap_or(""))
                .is_enabled(attivo)
                .width(280.0)
                .on_password_changed(
                    vista.callback(move |testo: String| Messaggio::Imposta(n, i, testo)),
                )
                .into(),
        }
    }

    fn intestazione(vista: &mut ViewContext<Self>, n: usize) -> View {
        let p = &PROGRAMMI[n];
        let pulsante: View = if p.comune() {
            View::empty()
        } else if eseguibile(p).is_file() {
            Button::new()
                .style(ButtonStyle::Accent)
                .on_click(vista.message(Messaggio::Avvia(n)))
                .content(format!("{} {}", t(Testo::Apri, l()), p.nome))
                .into()
        } else {
            TextBlock::new()
                .text(tw(testi::Testo::NonNellaCartella))
                .opacity(0.7)
                .into()
        };
        Grid::new()
            .columns([GridLength::Auto, GridLength::STAR, GridLength::Auto])
            .column_spacing(16.0)
            .margin(Thickness::new(0.0, 0.0, 0.0, 16.0))
            .children((
                icona(icona_di(p), 56.0),
                StackPanel::new()
                    .grid_column(1)
                    .vertical_alignment(VerticalAlignment::Center)
                    .children((
                        TextBlock::new()
                            .text(p.nome)
                            .font_size(26.0)
                            .font_weight(FontWeight::SEMI_BOLD),
                        TextBlock::new()
                            .text(t(p.descrizione, l()))
                            .opacity(0.7)
                            .text_wrapping(TextWrapping::Wrap),
                    )),
                Border::new()
                    .grid_column(2)
                    .vertical_alignment(VerticalAlignment::Center)
                    .content(pulsante),
            ))
            .into()
    }

    fn pagina(&self, vista: &mut ViewContext<Self>) -> View {
        let n = self.pagina;
        let p = &PROGRAMMI[n];
        let aperto = self.aperti.get(n).copied().unwrap_or(false);
        let mut righe: Vec<(u64, View)> = Vec::new();
        if aperto {
            righe.push((
                0,
                InfoBar::new()
                    .severity(InfoBarSeverity::Warning)
                    .message(t(Testo::Aperto, l()).replace("{}", p.nome))
                    .is_closable(false)
                    .is_open(true)
                    .into(),
            ));
        }
        if p.voci.is_empty() {
            righe.push((
                1,
                TextBlock::new()
                    .text(t(Testo::NessunaImpostazione, l()))
                    .opacity(0.7)
                    .into(),
            ));
        }
        for (i, v) in p.voci.iter().enumerate() {
            let controllo = Self::controllo(vista, n, i, !aperto);
            righe.push((
                10 + i as u64,
                Self::riga(
                    t(v.titolo, l()),
                    v.spiegazione.map(|s| t(s, l())),
                    controllo,
                ),
            ));
        }
        if p.comune() {
            // Solo su Windows: chi apre i file e dove stanno i programmi.
            righe.push((
                100,
                Self::riga(
                    tw(testi::Testo::ProgrammiPredefiniti),
                    Some(tw(testi::Testo::ProgrammiPredefinitiSpiegazione)),
                    Button::new()
                        .on_click(vista.message(Messaggio::ProgrammiPredefiniti))
                        .content(t(Testo::Scegli, l()))
                        .into(),
                ),
            ));
            righe.push((
                101,
                Self::riga(
                    tw(testi::Testo::CartellaProgrammi),
                    Some(&cartella().display().to_string()),
                    Button::new()
                        .on_click(vista.message(Messaggio::ApriCartella))
                        .content(tw(testi::Testo::ApriCartella))
                        .into(),
                ),
            ));
            if aggiorna::script(&cartella()).is_some() {
                righe.extend(self.aggiornamenti(vista));
            }
        }
        if p.ini().percorso().exists() {
            righe.push((
                200,
                Button::new()
                    .margin(Thickness::new(0.0, 16.0, 0.0, 0.0))
                    .on_click(vista.message(Messaggio::MostraFile(n)))
                    .content(t(Testo::MostraFile, l()))
                    .into(),
            ));
        }
        StackPanel::new()
            .children((
                Self::intestazione(vista, n),
                StackPanel::new().keyed_children(righe),
            ))
            .into()
    }

    /// Il titolo di una categoria nella barra, con una riga sopra. `windows-reactor` non ha
    /// `NavigationViewItemHeader`: è una voce che non si può scegliere.
    fn titolo(c: Categoria) -> View {
        NavigationViewItem::new()
            .selects_on_invoked(false)
            .slot(
                NavigationViewItemSlot::Content,
                Border::new()
                    .border_thickness(Thickness::new(0.0, 1.0, 0.0, 0.0))
                    .border_brush(ThemeBrush::CardStroke)
                    .margin(Thickness::new(-8.0, 6.0, 0.0, 0.0))
                    .padding(Thickness::new(0.0, 8.0, 0.0, 2.0))
                    .content(
                        TextBlock::new()
                            .text(t(c.nome(), l()))
                            .font_size(12.0)
                            .font_weight(FontWeight::SEMI_BOLD)
                            .opacity(0.7),
                    ),
            )
            .into()
    }

    fn voce(n: usize, scelta: bool) -> View {
        let p = &PROGRAMMI[n];
        NavigationViewItem::new()
            .tag(p.cartella)
            .is_selected(scelta)
            .slot(
                NavigationViewItemSlot::Content,
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(12.0)
                    .margin(Thickness::new(-8.0, 6.0, 0.0, 6.0))
                    .children((
                        icona(icona_di(p), 32.0),
                        TextBlock::new()
                            .text(p.nome)
                            .vertical_alignment(VerticalAlignment::Center),
                    )),
            )
            .into()
    }

    fn lancia(&mut self, contesto: &ComponentContext<Self>, compila: bool, solo: Option<String>) {
        let Some(script) = aggiorna::script(&cartella()) else {
            return;
        };
        if self.occupato.is_some() {
            return;
        }
        self.occupato = Some(compila);
        contesto.spawn_background(move |_| {
            Messaggio::Controllato(aggiorna::esegui(script, compila, solo))
        });
    }

    /// Le righe degli aggiornamenti, sotto le impostazioni comuni.
    fn aggiornamenti(&self, vista: &mut ViewContext<Self>) -> Vec<(u64, View)> {
        let libero = self.occupato.is_none();
        let mut pulsanti: Vec<(u64, View)> = vec![(
            0,
            Button::new()
                .is_enabled(libero)
                .on_click(vista.message(Messaggio::Controlla))
                .content(tw(testi::Testo::Controlla))
                .into(),
        )];
        if self.voci.iter().any(|v| v.stato == Stato::DaAggiornare) {
            pulsanti.push((
                1,
                Button::new()
                    .style(ButtonStyle::Accent)
                    .is_enabled(libero)
                    .on_click(vista.message(Messaggio::Aggiorna(None)))
                    .content(tw(testi::Testo::AggiornaTutto))
                    .into(),
            ));
        }
        let mut righe = vec![(
            110,
            Self::riga(
                tw(testi::Testo::Aggiornamenti),
                Some(tw(testi::Testo::AggiornamentiSpiegazione)),
                StackPanel::new()
                    .orientation(Orientation::Horizontal)
                    .spacing(8.0)
                    .keyed_children(pulsanti),
            ),
        )];
        if let Some(compila) = self.occupato {
            righe.push((
                111,
                InfoBar::new()
                    .severity(InfoBarSeverity::Informational)
                    .message(tw(if compila {
                        testi::Testo::Compilo
                    } else {
                        testi::Testo::Controllo
                    }))
                    .is_closable(false)
                    .is_open(true)
                    .into(),
            ));
        }
        if self
            .voci
            .iter()
            .any(|v| v.nome == "Plancia" && v.stato == Stato::AppenaAggiornato)
        {
            righe.push((
                112,
                InfoBar::new()
                    .severity(InfoBarSeverity::Success)
                    .message(tw(testi::Testo::RiapriPlancia))
                    .is_closable(false)
                    .is_open(true)
                    .into(),
            ));
        }
        for (i, v) in self.voci.iter().enumerate() {
            let testo = tw(match v.stato {
                Stato::Aggiornato => testi::Testo::Aggiornato,
                Stato::DaAggiornare => testi::Testo::Disponibile,
                Stato::AppenaAggiornato => testi::Testo::AppenaAggiornato,
                Stato::Saltato => testi::Testo::Saltato,
                Stato::Errore => testi::Testo::NonRiuscito,
            });
            let versioni = match v.stato {
                Stato::DaAggiornare if !v.installata.is_empty() => {
                    format!("{testo}: {} → {}", v.installata, v.github)
                }
                Stato::DaAggiornare => format!("{testo}: {}", v.github),
                Stato::AppenaAggiornato => format!("{testo}: {}", v.github),
                _ => format!("{testo} · {}", v.installata),
            };
            let controllo: View = if v.stato == Stato::DaAggiornare {
                Button::new()
                    .is_enabled(libero)
                    .on_click(vista.message(Messaggio::Aggiorna(Some(v.nome.clone()))))
                    .content(tw(testi::Testo::Aggiorna))
                    .into()
            } else {
                View::empty()
            };
            righe.push((
                120 + i as u64,
                Self::riga(&v.nome, Some(&versioni), controllo),
            ));
        }
        righe
    }

    fn imposta(&mut self, n: usize, i: usize, valore: &str) {
        let p = &PROGRAMMI[n];
        if self.aperti.get(n).copied().unwrap_or(false) {
            return;
        }
        let mut ini = p.ini();
        ini.scrivi(p.voci[i].chiave, valore);
        self.errore = ini
            .salva()
            .err()
            .map(|e| format!("{}: {e}", t(Testo::NonSalvato, l())));
    }
}

impl Component for Plancia {
    type Input = ();
    type Message = Messaggio;

    fn create(_: &(), contesto: &ComponentContext<Self>) -> Self {
        // L'icona si mette quando la finestra esiste già.
        contesto.spawn_background(|_| {
            std::thread::sleep(Duration::from_millis(250));
            Messaggio::Pronta
        });
        Self::giro(contesto);
        let pagina = rustbox::plancia::pagina_chiesta()
            .and_then(|c| PROGRAMMI.iter().position(|p| p.cartella == c))
            .unwrap_or(0);
        Plancia {
            pagina,
            errore: None,
            aperti: aperti(),
            voci: Vec::new(),
            occupato: None,
        }
    }

    fn update(&mut self, messaggio: Messaggio, contesto: &ComponentContext<Self>) {
        match messaggio {
            Messaggio::Pagina(Some(c)) => {
                if let Some(n) = PROGRAMMI.iter().position(|p| p.cartella == c) {
                    self.pagina = n;
                }
            }
            Messaggio::Imposta(n, i, valore) => self.imposta(n, i, &valore),
            Messaggio::Sfoglia(n, i) => {
                let titolo = t(Testo::SceltaCartella, l());
                contesto.spawn_background(move |_| {
                    Messaggio::Scelta(n, i, rfd::FileDialog::new().set_title(titolo).pick_folder())
                });
            }
            Messaggio::Scelta(n, i, Some(cartella)) => {
                self.imposta(n, i, &cartella.display().to_string())
            }
            Messaggio::Avvia(n) => {
                let _ = std::process::Command::new(eseguibile(&PROGRAMMI[n])).spawn();
            }
            Messaggio::MostraFile(n) => {
                let _ = std::process::Command::new("explorer")
                    .arg(format!("/select,{}", PROGRAMMI[n].ini().percorso().display()))
                    .spawn();
            }
            Messaggio::ApriCartella => {
                let _ = std::process::Command::new("explorer")
                    .arg(cartella())
                    .spawn();
            }
            Messaggio::ProgrammiPredefiniti => {
                let _ = std::process::Command::new("explorer")
                    .arg("ms-settings:defaultapps")
                    .spawn();
            }
            Messaggio::Pronta => rustbox::finestra::icona(),
            Messaggio::Controlla => self.lancia(contesto, false, None),
            Messaggio::Aggiorna(solo) => self.lancia(contesto, true, solo),
            Messaggio::Controllato(esito) => {
                self.occupato = None;
                match esito {
                    Ok(nuove) => {
                        self.errore = None;
                        // Aggiornandone uno solo tornano solo i suoi dati.
                        for v in nuove {
                            match self.voci.iter_mut().find(|a| a.nome == v.nome) {
                                Some(a) => *a = v,
                                None => self.voci.push(v),
                            }
                        }
                    }
                    Err(e) => {
                        self.errore = Some(format!("{}: {e}", tw(testi::Testo::NonRiuscito)))
                    }
                }
            }
            Messaggio::Giro => {
                self.aperti = aperti();
                Self::giro(contesto);
            }
            Messaggio::Pagina(None) | Messaggio::Scelta(_, _, None) | Messaggio::Niente => {}
        }
    }

    fn view(&self, _: &(), vista: &mut ViewContext<Self>) -> View {
        vista.window_title("Plancia — Rustbox");
        vista.window_visuals(
            WindowVisuals::new()
                .client_size(860.0, 600.0)
                .backdrop(WindowBackdrop::Mica),
        );
        let voci: Vec<(u64, View)> = righe()
            .into_iter()
            .map(|r| match r {
                Riga::Titolo(c) => (1000 + c as u64, Self::titolo(c)),
                Riga::Pagina(n) => (n as u64, Self::voce(n, n == self.pagina)),
            })
            .collect();
        let errore: View = match &self.errore {
            Some(e) => InfoBar::new()
                .severity(InfoBarSeverity::Error)
                .message(e.clone())
                .is_open(true)
                .into(),
            None => View::empty(),
        };
        let pagina = self.pagina(vista);
        NavigationView::new()
            .pane_display_mode(NavigationViewPaneDisplayMode::Left)
            .is_settings_visible(false)
            .is_pane_toggle_button_visible(false)
            .is_back_button_visible(NavigationViewBackButtonVisible::Collapsed)
            .open_pane_length(220.0)
            .on_selected_tag_changed(vista.callback(Messaggio::Pagina))
            .slots([
                SlotView::collection(NavigationViewSlot::MenuItems, voci),
                SlotView::new(
                    NavigationViewSlot::Content,
                    ScrollViewer::new().content(
                        StackPanel::new()
                            .margin(Thickness::new(32.0, 24.0, 32.0, 24.0))
                            .max_width(720.0)
                            .horizontal_alignment(HorizontalAlignment::Left)
                            .children((errore, pagina)),
                    ),
                ),
            ])
    }
}

pub fn avvia() {
    if let Err(e) = App::run_component::<Plancia>(()) {
        eprintln!("Impossibile aprire la finestra: {e}");
    }
}
