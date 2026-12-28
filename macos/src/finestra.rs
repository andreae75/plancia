//! L'applicazione e la sua finestra. A sinistra l'elenco dei programmi (una tabella in
//! stile barra laterale), a destra la pagina di quello scelto: icona, nome, «Apri» e le
//! sue impostazioni. Ogni modifica si scrive subito nel file del programma, rileggendolo
//! prima, così le voci che la Plancia non conosce restano com'erano.
//!
//! Se il programma è aperto le impostazioni si vedono ma non si cambiano: alla chiusura
//! il programma riscrive il file con le sue. Un controllo ogni secondo e mezzo se ne
//! accorge e riapre la pagina.

use std::cell::RefCell;
use std::path::Path;

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAlert, NSApplication, NSApplicationDelegate, NSBackingStoreType, NSButton, NSColor,
    NSControlStateValueOff, NSControlStateValueOn, NSControlTextEditingDelegate, NSFont, NSImage,
    NSImageScaling, NSImageView, NSLayoutAttribute, NSPopUpButton, NSScrollView, NSSecureTextField, NSStackView,
    NSTableCellView, NSTableColumn, NSTableView, NSTableViewDataSource, NSTableViewDelegate,
    NSTableViewStyle, NSTextField, NSView, NSWindow, NSWindowDelegate, NSWindowStyleMask,
    NSWorkspace,
};
use objc2_foundation::{
    MainThreadMarker, NSEdgeInsets, NSIndexSet, NSInteger, NSNotification, NSPoint, NSRect, NSSize,
    NSTimer,
};
use plancia_nucleo::{Ini, Lingua, PROGRAMMI, Programma, Riga, Testo, Tipo, righe, t};
use rustbox::mac::{self as rb, Barra, Voce, ns};

const LARGA: f64 = 420.0;

struct Stato {
    lingua: Lingua,
    finestra: Retained<NSWindow>,
    tabella: Retained<NSTableView>,
    pagina: Retained<NSStackView>,
    scelto: usize,
    /// Se il programma della pagina era aperto quando la si è disegnata.
    aperto: bool,
    /// I campi dei cookie della pagina, con il numero della loro voce.
    segreti: Vec<(usize, Retained<NSSecureTextField>)>,
    /// Le etichette con le cartelle scelte.
    cartelle: Vec<(usize, Retained<NSTextField>)>,
}

thread_local! {
    static STATO: RefCell<Option<Stato>> = const { RefCell::new(None) };
}

/// Fa `f` sullo stato, se c'è e non è già in uso (un comando che arriva mentre
/// un'altra finestra modale gira lo trova occupato e lascia perdere).
fn con<R>(f: impl FnOnce(&mut Stato) -> R) -> Option<R> {
    STATO.with(|s| s.try_borrow_mut().ok()?.as_mut().map(f))
}

fn lingua() -> Lingua {
    con(|s| s.lingua).unwrap_or(Lingua::En)
}

fn tr(testo: Testo) -> &'static str {
    t(testo, lingua())
}

define_class!(
    /// Il delegato dell'applicazione, della finestra e della tabella; riceve anche i
    /// comandi dei controlli della pagina (il numero della voce arriva con `tag()`).
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PlanciaDelegato"]
    struct Delegato;

    unsafe impl NSObjectProtocol for Delegato {}

    unsafe impl NSApplicationDelegate for Delegato {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn avviata(&self, _: &NSNotification) {
            crea_finestra(self);
        }

        #[unsafe(method(applicationShouldTerminateAfterLastWindowClosed:))]
        fn chiudi_con_la_finestra(&self, _: &NSApplication) -> bool {
            true
        }
    }

    unsafe impl NSWindowDelegate for Delegato {
        #[unsafe(method(windowWillClose:))]
        fn si_chiude(&self, _: &NSNotification) {
            salva_segreti();
        }
    }

    unsafe impl NSControlTextEditingDelegate for Delegato {}

    unsafe impl NSTableViewDataSource for Delegato {
        #[unsafe(method(numberOfRowsInTableView:))]
        fn quante(&self, _: &NSTableView) -> NSInteger {
            righe().len() as NSInteger
        }
    }

    unsafe impl NSTableViewDelegate for Delegato {
        #[unsafe(method_id(tableView:viewForTableColumn:row:))]
        fn riga(&self, _: &NSTableView, _: Option<&NSTableColumn>, riga: NSInteger) -> Option<Retained<NSView>> {
            righe().get(riga as usize).map(|r| {
                Retained::into_super(match r {
                    Riga::Titolo(c) => titolo_della_barra(self.mtm(), tr(c.nome())),
                    Riga::Pagina(n) => riga_della_barra(self.mtm(), &PROGRAMMI[*n]),
                })
            })
        }

        // I titoli delle categorie: righe di gruppo, più basse e che non si scelgono.
        #[unsafe(method(tableView:isGroupRow:))]
        fn di_gruppo(&self, _: &NSTableView, riga: NSInteger) -> bool {
            pagina_della_riga(riga).is_none()
        }

        #[unsafe(method(tableView:shouldSelectRow:))]
        fn si_sceglie(&self, _: &NSTableView, riga: NSInteger) -> bool {
            pagina_della_riga(riga).is_some()
        }

        #[unsafe(method(tableView:heightOfRow:))]
        fn alta(&self, _: &NSTableView, riga: NSInteger) -> f64 {
            if pagina_della_riga(riga).is_some() { 38.0 } else { 28.0 }
        }

        #[unsafe(method(tableViewSelectionDidChange:))]
        fn scelta_cambiata(&self, _: &NSNotification) {
            salva_segreti();
            let mtm = self.mtm();
            con(|s| {
                if let Some(n) = pagina_della_riga(s.tabella.selectedRow())
                    && n != s.scelto
                {
                    s.scelto = n;
                    disegna_pagina(s, self, mtm);
                }
            });
        }
    }

    impl Delegato {
        #[unsafe(method(spunta:))]
        fn spunta(&self, mittente: &NSButton) {
            let sì = mittente.state() == NSControlStateValueOn;
            scrivi(mittente.tag() as usize, if sì { "true" } else { "false" });
        }

        #[unsafe(method(scelta:))]
        fn scelta(&self, mittente: &NSPopUpButton) {
            let n = mittente.tag() as usize;
            let Some(voce) = con(|s| &PROGRAMMI[s.scelto].voci[n]) else { return };
            if let Tipo::Scelta(voci) = voce.tipo
                && let Some((valore, _)) = voci.get(mittente.indexOfSelectedItem().max(0) as usize)
            {
                scrivi(n, valore);
            }
        }

        #[unsafe(method(scegliCartella:))]
        fn scegli_cartella(&self, mittente: &NSButton) {
            let n = mittente.tag() as usize;
            // La finestra di scelta gira fuori dallo stato: intanto arrivano i controlli del timer.
            let Some(cartella) = rb::scegli_cartella(self.mtm(), tr(Testo::SceltaCartella)) else { return };
            let testo = cartella.display().to_string();
            if scrivi(n, &testo) {
                con(|s| {
                    for (i, etichetta) in &s.cartelle {
                        if *i == n {
                            etichetta.setStringValue(&ns(&testo));
                            etichetta.setToolTip(Some(&ns(&testo)));
                        }
                    }
                });
            }
        }

        #[unsafe(method(segreto:))]
        fn segreto(&self, _: &NSSecureTextField) {
            salva_segreti();
        }

        #[unsafe(method(apriProgramma:))]
        fn apri_programma(&self, _: Option<&AnyObject>) {
            if let Some(p) = con(|s| &PROGRAMMI[s.scelto]) {
                rb::apri_app_di_rustbox(p.nome);
            }
        }

        #[unsafe(method(mostraFile:))]
        fn mostra_file(&self, _: Option<&AnyObject>) {
            if let Some(p) = con(|s| &PROGRAMMI[s.scelto]) {
                let ini = p.ini();
                let file = ini.percorso();
                rb::mostra_nel_finder(if file.exists() { file } else { file.parent().unwrap_or(file) });
            }
        }

        /// ⌘1…⌘9 dal menu Vista: arriva la posizione in `PROGRAMMI`.
        #[unsafe(method(vai:))]
        fn vai(&self, mittente: Option<&AnyObject>) {
            let n = rb::etichetta_di(mittente) as usize;
            if let Some(riga) = righe().iter().position(|r| *r == Riga::Pagina(n))
                && let Some(tabella) = con(|s| s.tabella.clone())
            {
                tabella.selectRowIndexes_byExtendingSelection(&NSIndexSet::indexSetWithIndex(riga), false);
            }
        }

        /// Ogni secondo e mezzo: se il programma della pagina si è aperto o chiuso, la ridisegna.
        #[unsafe(method(controlla:))]
        fn controlla(&self, _: &NSTimer) {
            let mtm = self.mtm();
            con(|s| {
                if rb::app_aperta(PROGRAMMI[s.scelto].id) != s.aperto {
                    disegna_pagina(s, self, mtm);
                }
            });
        }
    }
);

impl Delegato {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(());
        unsafe { msg_send![super(this), init] }
    }
}

/// Scrive una voce del programma della pagina nel suo file, rileggendolo prima.
/// `false` (e un avviso) se non si è potuto salvare.
fn scrivi(voce: usize, valore: &str) -> bool {
    let Some((p, finestra)) = con(|s| (&PROGRAMMI[s.scelto], s.finestra.clone())) else { return false };
    let Some(v) = p.voci.get(voce) else { return false };
    let mut ini = p.ini();
    if ini.leggi(v.chiave).unwrap_or("") == valore && ini.percorso().exists() {
        return true;
    }
    ini.scrivi(v.chiave, valore);
    match ini.salva() {
        Ok(()) => true,
        Err(e) => {
            let a = NSAlert::new(finestra.mtm());
            a.setMessageText(&ns(tr(Testo::NonSalvato)));
            a.setInformativeText(&ns(&format!("{}\n{e}", ini.percorso().display())));
            a.beginSheetModalForWindow_completionHandler(&finestra, None);
            false
        }
    }
}

/// I cookie scritti nella pagina finiscono nel file (solo se sono cambiati).
fn salva_segreti() {
    let Some(campi) = con(|s| {
        s.segreti
            .iter()
            .filter(|_| !s.aperto)
            .map(|(n, campo)| (*n, campo.stringValue().to_string().trim().to_string()))
            .collect::<Vec<_>>()
    }) else {
        return;
    };
    for (n, valore) in campi {
        scrivi(n, &valore);
    }
}

/// L'icona di un programma: quella della sua app, se è installata.
fn icona_di(p: &Programma) -> Retained<NSImage> {
    if p.comune() {
        // La pagina comune ha l'icona della Plancia: quella della sua app (…/Plancia.app/Contents/MacOS/Plancia).
        let app = std::env::current_exe().ok().and_then(|e| e.ancestors().nth(3).map(|a| a.to_path_buf()));
        if let Some(app) = app.filter(|a| a.extension().is_some_and(|e| e == "app")) {
            return NSWorkspace::sharedWorkspace().iconForFile(&ns(&app.display().to_string()));
        }
        return rb::simbolo("gearshape.2", p.nome).unwrap_or_default();
    }
    match rb::app_di_rustbox(p.nome) {
        Some(app) => NSWorkspace::sharedWorkspace().iconForFile(&ns(&app.display().to_string())),
        None => rb::simbolo("app.dashed", p.nome).unwrap_or_default(),
    }
}

/// L'icona di un programma grande `lato` punti: l'immagine si allarga a tutto lo spazio
/// (da sola AppKit la lascerebbe a 32 punti).
fn vista_icona(mtm: MainThreadMarker, p: &Programma, lato: f64) -> Retained<NSImageView> {
    let immagine = icona_di(p);
    immagine.setSize(NSSize::new(lato, lato));
    let v = NSImageView::imageViewWithImage(&immagine, mtm);
    v.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
    rb::misura(&v, Some(lato), Some(lato));
    v
}

/// La pagina di una riga della barra; `None` per i titoli e per nessuna riga (-1).
fn pagina_della_riga(riga: NSInteger) -> Option<usize> {
    match righe().get(usize::try_from(riga).ok()?)? {
        Riga::Pagina(n) => Some(*n),
        Riga::Titolo(_) => None,
    }
}

fn titolo_della_barra(mtm: MainThreadMarker, nome: &str) -> Retained<NSTableCellView> {
    let cella = NSTableCellView::new(mtm);
    let nome = rb::grassetto(mtm, nome, 11.0);
    nome.setTextColor(Some(&NSColor::secondaryLabelColor()));
    unsafe { cella.setTextField(Some(&nome)) };
    rb::aggancia(&nome, &cella, NSEdgeInsets { top: 9.0, left: 4.0, bottom: 3.0, right: 4.0 });
    cella
}

fn riga_della_barra(mtm: MainThreadMarker, p: &Programma) -> Retained<NSTableCellView> {
    let cella = NSTableCellView::new(mtm);
    let immagine = vista_icona(mtm, p, 28.0);
    let nome = rb::etichetta(mtm, p.nome);
    unsafe { cella.setImageView(Some(&immagine)) };
    unsafe { cella.setTextField(Some(&nome)) };
    let fila = rb::pila(mtm, false, 8.0);
    fila.addArrangedSubview(&immagine);
    fila.addArrangedSubview(&nome);
    rb::aggancia(&fila, &cella, NSEdgeInsets { top: 2.0, left: 4.0, bottom: 2.0, right: 4.0 });
    cella
}

/// Un testo piccolo e grigio che va a capo.
fn spiegazione(mtm: MainThreadMarker, testo: &str) -> Retained<NSTextField> {
    let e = rb::etichetta_a_capo(mtm, testo, LARGA);
    e.setFont(Some(&NSFont::systemFontOfSize(NSFont::smallSystemFontSize())));
    e.setTextColor(Some(&NSColor::secondaryLabelColor()));
    e
}

fn disegna_pagina(s: &mut Stato, d: &Delegato, mtm: MainThreadMarker) {
    let l = s.lingua;
    let p = &PROGRAMMI[s.scelto];
    let destinatario: Option<&AnyObject> = Some(d);
    let pagina = &s.pagina;
    rb::svuota(pagina);
    s.segreti.clear();
    s.cartelle.clear();
    s.aperto = rb::app_aperta(p.id);
    let installato = p.comune() || rb::app_di_rustbox(p.nome).is_some();

    // In cima: icona, nome, cosa fa, «Apri».
    let testa = rb::pila(mtm, false, 12.0);
    let icona = vista_icona(mtm, p, 64.0);
    testa.addArrangedSubview(&icona);
    let nomi = rb::pila(mtm, true, 2.0);
    nomi.setAlignment(NSLayoutAttribute::Leading);
    nomi.addArrangedSubview(&rb::grassetto(mtm, p.nome, 20.0));
    // Va a capo invece di accorciarsi con «…».
    nomi.addArrangedSubview(&spiegazione(mtm, t(p.descrizione, l)));
    testa.addArrangedSubview(&nomi);
    testa.addArrangedSubview(&rb::molla(mtm));
    if !p.comune() {
        let apri = rb::pulsante(mtm, t(Testo::Apri, l), Some("arrow.up.forward.app"), destinatario, sel!(apriProgramma:));
        apri.setEnabled(installato);
        testa.addArrangedSubview(&apri);
    }
    pagina.addArrangedSubview(&testa);
    // Larga quanto la pagina meno i margini (24 + 24): «Apri» sta a destra.
    testa
        .widthAnchor()
        .constraintEqualToAnchor_constant(&pagina.widthAnchor(), -48.0)
        .setActive(true);
    if !installato {
        pagina.addArrangedSubview(&spiegazione(mtm, t(Testo::NonInstallato, l)));
    }
    if s.aperto && !p.voci.is_empty() {
        let avviso = rb::etichetta_a_capo(mtm, &t(Testo::Aperto, l).replace("{}", p.nome), LARGA);
        avviso.setTextColor(Some(&NSColor::systemOrangeColor()));
        pagina.addArrangedSubview(&avviso);
    }
    pagina.addArrangedSubview(&spazio(mtm, 4.0));

    // Le impostazioni, lette adesso dal file.
    let ini: Ini = p.ini();
    if p.voci.is_empty() {
        pagina.addArrangedSubview(&rb::etichetta_a_capo(mtm, t(Testo::NessunaImpostazione, l), LARGA));
    }
    for (n, v) in p.voci.iter().enumerate() {
        let tag = n as isize;
        let gruppo = rb::pila(mtm, true, 4.0);
        gruppo.setAlignment(NSLayoutAttribute::Leading);
        match v.tipo {
            // I riquadri di Stiva: Stiva c'è solo su Linux.
            Tipo::Riquadro | Tipo::Riquadri | Tipo::Scritta => {}
            Tipo::Spunta => {
                let c = unsafe {
                    NSButton::checkboxWithTitle_target_action(&ns(t(v.titolo, l)), destinatario, Some(sel!(spunta:)), mtm)
                };
                c.setState(if v.spuntata(&ini) { NSControlStateValueOn } else { NSControlStateValueOff });
                c.setTag(tag);
                c.setEnabled(!s.aperto);
                gruppo.addArrangedSubview(&c);
            }
            Tipo::Scelta(voci) => {
                gruppo.addArrangedSubview(&rb::grassetto(mtm, t(v.titolo, l), 13.0));
                let menu = NSPopUpButton::new(mtm);
                for (_, nome) in voci {
                    menu.addItemWithTitle(&ns(t(*nome, l)));
                }
                let attuale = v.valore(&ini);
                let i = voci.iter().position(|(c, _)| *c == attuale).unwrap_or(0);
                menu.selectItemAtIndex(i as isize);
                unsafe {
                    menu.setTarget(destinatario);
                    menu.setAction(Some(sel!(scelta:)));
                }
                menu.setTag(tag);
                menu.setEnabled(!s.aperto);
                gruppo.addArrangedSubview(&menu);
            }
            Tipo::Cartella => {
                gruppo.addArrangedSubview(&rb::grassetto(mtm, t(v.titolo, l), 13.0));
                let fila = rb::pila(mtm, false, 8.0);
                let cartella = v.valore(&ini);
                let etichetta = rb::etichetta(mtm, &cartella);
                etichetta.setToolTip(Some(&ns(&cartella)));
                etichetta.setSelectable(true);
                rb::misura(&etichetta, Some(LARGA - 100.0), None);
                fila.addArrangedSubview(&etichetta);
                let scegli = rb::pulsante(mtm, t(Testo::Scegli, l), None, destinatario, sel!(scegliCartella:));
                scegli.setTag(tag);
                scegli.setEnabled(!s.aperto);
                fila.addArrangedSubview(&scegli);
                gruppo.addArrangedSubview(&fila);
                s.cartelle.push((n, etichetta));
            }
            Tipo::Segreto => {
                gruppo.addArrangedSubview(&rb::grassetto(mtm, t(v.titolo, l), 13.0));
                let campo = NSSecureTextField::new(mtm);
                campo.setStringValue(&ns(ini.leggi(v.chiave).unwrap_or("")));
                unsafe {
                    campo.setTarget(destinatario);
                    campo.setAction(Some(sel!(segreto:)));
                }
                if let Some(cella) = campo.cell() {
                    cella.setSendsActionOnEndEditing(true);
                }
                campo.setTag(tag);
                campo.setEnabled(!s.aperto);
                rb::misura(&campo, Some(LARGA), None);
                gruppo.addArrangedSubview(&campo);
                s.segreti.push((n, campo));
            }
        }
        if let Some(sp) = v.spiegazione {
            gruppo.addArrangedSubview(&spiegazione(mtm, t(sp, l)));
        }
        pagina.addArrangedSubview(&gruppo);
    }

    // In fondo: dove sta il file.
    if ini.percorso().exists() {
        pagina.addArrangedSubview(&spazio(mtm, 4.0));
        let fila = rb::pila(mtm, false, 8.0);
        fila.addArrangedSubview(&rb::pulsante(mtm, t(Testo::MostraFile, l), Some("folder"), destinatario, sel!(mostraFile:)));
        fila.addArrangedSubview(&rb::nota(mtm, &corto(ini.percorso())));
        pagina.addArrangedSubview(&fila);
    }
}

/// Il percorso con `~` al posto della cartella di casa.
fn corto(percorso: &Path) -> String {
    let tutto = percorso.display().to_string();
    match std::env::var("HOME") {
        Ok(casa) if tutto.starts_with(&casa) => format!("~{}", &tutto[casa.len()..]),
        _ => tutto,
    }
}

fn crea_finestra(d: &Delegato) {
    let mtm = d.mtm();
    let l = lingua();
    let finestra = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(760.0, 520.0)),
            NSWindowStyleMask::Titled
                | NSWindowStyleMask::Closable
                | NSWindowStyleMask::Miniaturizable
                | NSWindowStyleMask::Resizable,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { finestra.setReleasedWhenClosed(false) };
    finestra.setTitle(&ns("Plancia"));
    finestra.setSubtitle(&ns(t(Testo::Sottotitolo, l)));
    finestra.setContentMinSize(NSSize::new(640.0, 420.0));
    finestra.setDelegate(Some(ProtocolObject::from_ref(d)));

    // La barra laterale.
    let tabella = NSTableView::new(mtm);
    let colonna = NSTableColumn::initWithIdentifier(NSTableColumn::alloc(mtm), &ns("programma"));
    tabella.addTableColumn(&colonna);
    tabella.setHeaderView(None);
    tabella.setStyle(NSTableViewStyle::SourceList);
    tabella.setRowHeight(38.0);
    tabella.setFloatsGroupRows(false);
    unsafe {
        tabella.setDataSource(Some(ProtocolObject::from_ref(d)));
        tabella.setDelegate(Some(ProtocolObject::from_ref(d)));
    }
    let barra = NSScrollView::new(mtm);
    barra.setDocumentView(Some(&tabella));
    barra.setHasVerticalScroller(true);
    barra.setAutohidesScrollers(true);
    barra.setDrawsBackground(false);
    rb::misura(&barra, Some(200.0), None);

    // La pagina, che scorre se è lunga.
    let (scorrimento, pagina) = rb::scorrevole(mtm, 14.0);
    pagina.setEdgeInsets(NSEdgeInsets { top: 20.0, left: 24.0, bottom: 20.0, right: 24.0 });

    let tutto = rb::pila(mtm, false, 0.0);
    tutto.setAlignment(NSLayoutAttribute::Top);
    tutto.addArrangedSubview(&barra);
    tutto.addArrangedSubview(&scorrimento);
    barra.heightAnchor().constraintEqualToAnchor(&tutto.heightAnchor()).setActive(true);
    scorrimento.heightAnchor().constraintEqualToAnchor(&tutto.heightAnchor()).setActive(true);
    if let Some(contenuto) = finestra.contentView() {
        rb::aggancia(&tutto, &contenuto, rb::margini(0.0));
    }

    STATO.with_borrow_mut(|s| {
        if let Some(s) = s.as_mut() {
            s.finestra = finestra.clone();
            s.tabella = tabella.clone();
            s.pagina = pagina.clone();
        }
    });
    con(|s| disegna_pagina(s, d, mtm));
    tabella.selectRowIndexes_byExtendingSelection(&NSIndexSet::indexSetWithIndex(0), false);

    if !finestra.setFrameAutosaveName(&ns("Plancia")) || !finestra.setFrameUsingName(&ns("Plancia")) {
        finestra.center();
    }
    finestra.makeKeyAndOrderFront(None);
    #[allow(deprecated)]
    NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
    let _ = rb::ogni(1.5, d, sel!(controlla:));
}

pub fn avvia(lingua: Lingua) {
    let mtm = rb::principale();
    let d = Delegato::new(mtm);
    // Lo stato nasce con viste vuote: la finestra le sostituisce appena si apre.
    STATO.with_borrow_mut(|s| {
        *s = Some(Stato {
            lingua,
            finestra: unsafe { NSWindow::new(mtm) },
            tabella: NSTableView::new(mtm),
            pagina: NSStackView::new(mtm),
            scelto: 0,
            aperto: false,
            segreti: Vec::new(),
            cartelle: Vec::new(),
        })
    });
    // Nell'ordine della barra; dopo la nona pagina i tasti sono finiti.
    let vai: Vec<Voce> = righe()
        .into_iter()
        .filter_map(|r| if let Riga::Pagina(n) = r { Some(n) } else { None })
        .enumerate()
        .map(|(i, n)| {
            let tasto = if i < 9 { (i + 1).to_string() } else { String::new() };
            Voce::new(PROGRAMMI[n].nome, sel!(vai:), &tasto).etichetta(n as isize)
        })
        .collect();
    rb::avvia(mtm, ProtocolObject::from_ref(&*d), |app| {
        Barra::nuova(mtm, "Plancia", lingua, None)
            .archivio(vec![Voce::new(t(Testo::ApriProgramma, lingua), sel!(apriProgramma:), "o")])
            .composizione()
            .vista(vai)
            .finestra()
            .installa(app);
    });
}

/// Uno spazio vuoto alto `alto` punti, tra un gruppo e l'altro.
fn spazio(mtm: MainThreadMarker, alto: f64) -> Retained<NSView> {
    let v = NSView::new(mtm);
    rb::misura(&v, None, Some(alto));
    v
}
