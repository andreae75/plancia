//! Il pannello di controllo di Rustbox: quali programmi ci sono, quali impostazioni
//! hanno e come si chiamano nelle sei lingue. Leggere e scrivere i file lo fa
//! `rustbox::impostazioni`; le finestre stanno in `macos/` e `winui/`.
//!
//! Ogni programma tiene le sue impostazioni nel suo `impostazioni.ini` (nella cartella
//! di configurazione del sistema): la Plancia cambia solo le voci che conosce e lascia
//! il resto com'è.

mod testi;

use std::path::PathBuf;

pub use rustbox::Lingua;
pub use rustbox::impostazioni::Ini;
pub use testi::{Testo, t};

/// Che controllo serve per una voce.
pub enum Tipo {
    /// Sì o no: una casella da spuntare.
    Spunta,
    /// Una tra queste: il valore scritto nel file e il suo nome.
    Scelta(&'static [(&'static str, Testo)]),
    /// Una cartella, scelta dal Finder.
    Cartella,
    /// Un testo da non mostrare in chiaro (un cookie). Resta solo nel file del Mac.
    Segreto,
}

/// Una voce del file delle impostazioni di un programma.
pub struct Voce {
    pub chiave: &'static str,
    pub tipo: Tipo,
    pub titolo: Testo,
    pub spiegazione: Option<Testo>,
    /// Il valore che il programma usa se nel file non c'è: `true`, `auto`, `~/Pictures/…`.
    pub predefinito: &'static str,
}

impl Voce {
    /// Il valore di questa voce nel file, o quello predefinito.
    pub fn valore(&self, ini: &Ini) -> String {
        match ini.leggi(self.chiave).filter(|v| !v.is_empty()) {
            Some(v) => v.to_string(),
            None => espandi(self.predefinito),
        }
    }

    pub fn spuntata(&self, ini: &Ini) -> bool {
        ini.sì_o_no(self.chiave, self.predefinito == "true")
    }
}

/// `~/…` diventa la cartella di casa.
fn espandi(percorso: &str) -> String {
    match (percorso.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(resto), Some(casa)) => PathBuf::from(casa).join(resto).display().to_string(),
        _ => percorso.to_string(),
    }
}

/// I gruppi della barra laterale. Per aggiungerne uno: una variante qui, il suo posto in
/// `CATEGORIE`, il suo nome in `testi.rs`. Finché non ha programmi non si vede.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Categoria {
    Utilita,
    Svago,
}

/// Le categorie, nell'ordine in cui si vedono.
pub const CATEGORIE: &[Categoria] = &[Categoria::Utilita, Categoria::Svago];

impl Categoria {
    pub fn nome(self) -> Testo {
        match self {
            Categoria::Utilita => Testo::CategoriaUtilita,
            Categoria::Svago => Testo::CategoriaSvago,
        }
    }
}

/// Una riga della barra laterale.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Riga {
    /// Il titolo di un gruppo, che non si può scegliere.
    Titolo(Categoria),
    /// Una pagina: la sua posizione in `PROGRAMMI`.
    Pagina(usize),
}

/// La barra laterale: prima le pagine senza categoria (Rustbox), poi ogni categoria che ha
/// dei programmi, con il suo titolo.
pub fn righe() -> Vec<Riga> {
    let di = |c: Option<Categoria>| {
        (0..PROGRAMMI.len()).filter(move |n| PROGRAMMI[*n].categoria == c).map(Riga::Pagina)
    };
    let mut righe: Vec<Riga> = di(None).collect();
    for c in CATEGORIE {
        let mut pagine = di(Some(*c)).peekable();
        if pagine.peek().is_some() {
            righe.push(Riga::Titolo(*c));
            righe.extend(pagine);
        }
    }
    righe
}

/// Un programma di Rustbox.
pub struct Programma {
    /// Il nome dell'app (`Rustabile.app`).
    pub nome: &'static str,
    /// L'identificativo dell'app sul Mac, per sapere se è aperta.
    pub id: &'static str,
    /// La cartella delle sue impostazioni e il gruppo nel file.
    pub cartella: &'static str,
    pub gruppo: &'static str,
    /// Dove sta nella barra laterale; `None` solo per la pagina comune.
    pub categoria: Option<Categoria>,
    pub descrizione: Testo,
    pub voci: &'static [Voce],
}

impl Programma {
    /// La pagina comune (Rustbox), che non è un'app da aprire.
    pub fn comune(&self) -> bool {
        self.id.is_empty()
    }

    /// Il suo file delle impostazioni, letto adesso.
    pub fn ini(&self) -> Ini {
        Ini::di(self.cartella, self.gruppo)
    }
}

const VOCE_LINGUA: Voce = Voce {
    chiave: "lingua",
    tipo: Tipo::Scelta(LINGUE),
    titolo: Testo::Lingua,
    spiegazione: Some(Testo::LinguaComuneSpiegazione),
    predefinito: "auto",
};

// «Solo una copia aperta» serve solo su Windows: sul Mac un'app è già una sola.
const UNA_COPIA_COMUNE: Voce = Voce {
    chiave: "una_copia",
    tipo: Tipo::Spunta,
    titolo: Testo::UnaCopia,
    spiegazione: Some(Testo::UnaCopiaSpiegazione),
    predefinito: "true",
};

/// Per un programma: la sua scelta, o quella comune (`rustbox::impostazioni::una_copia`).
const UNA_COPIA: Voce = Voce {
    chiave: "una_copia",
    tipo: Tipo::Scelta(&[
        ("generale", Testo::ComeRustbox),
        ("true", Testo::Si),
        ("false", Testo::No),
    ]),
    titolo: Testo::UnaCopia,
    spiegazione: Some(Testo::UnaCopiaSpiegazione),
    predefinito: "generale",
};

const RIPRENDI_FUMETTO: Voce = Voce {
    chiave: "riprendi",
    tipo: Tipo::Spunta,
    titolo: Testo::RiprendiPagina,
    spiegazione: Some(Testo::RiprendiPaginaSpiegazione),
    predefinito: "true",
};

/// I formati di Typst che Portolano accetta.
const FORMATO_PAGINA: Voce = Voce {
    chiave: "pagina",
    tipo: Tipo::Scelta(&[
        ("a4", Testo::A4),
        ("us-letter", Testo::Lettera),
        ("a5", Testo::A5),
    ]),
    titolo: Testo::FormatoPagina,
    spiegazione: Some(Testo::FormatoPaginaSpiegazione),
    predefinito: "a4",
};

/// Il volume con cui parte Periscopio.
const VOLUME_AVVIO: Voce = Voce {
    chiave: "volume",
    tipo: Tipo::Scelta(&[
        ("ultimo", Testo::ComeUltimaVolta),
        ("100", Testo::Volume100),
        ("75", Testo::Volume75),
        ("50", Testo::Volume50),
        ("25", Testo::Volume25),
    ]),
    titolo: Testo::VolumeAvvio,
    spiegazione: None,
    predefinito: "ultimo",
};

const LINGUE: &[(&str, Testo)] = &[
    ("auto", Testo::LinguaDelSistema),
    ("it", Testo::Italiano),
    ("en", Testo::Inglese),
    ("de", Testo::Tedesco),
    ("es", Testo::Spagnolo),
    ("fr", Testo::Francese),
    ("pt", Testo::Portoghese),
];

/// Le pagine: prima quella comune, poi i programmi della raccolta. L'ordine in cui si
/// vedono, divise per categoria, lo dà `righe`.
pub const PROGRAMMI: &[Programma] = &[
    // Le impostazioni che valgono per tutti; i programmi le leggono con `rustbox`.
    Programma {
        nome: "Rustbox",
        id: "",
        cartella: "rustbox",
        gruppo: "Rustbox",
        categoria: None,
        descrizione: Testo::DescrizioneRustbox,
        voci: if cfg!(windows) {
            &[VOCE_LINGUA, UNA_COPIA_COMUNE] as &[Voce]
        } else {
            &[VOCE_LINGUA]
        },
    },
    Programma {
        nome: "Pescatore",
        id: "io.github.andreae75.pescatore",
        cartella: "pescatore",
        gruppo: "Pescatore",
        categoria: Some(Categoria::Svago),
        descrizione: Testo::DescrizionePescatore,
        voci: &[
            Voce {
                chiave: "cartella",
                tipo: Tipo::Cartella,
                titolo: Testo::CartellaSalvataggio,
                spiegazione: None,
                predefinito: "~/Pictures/Pescatore",
            },
            Voce {
                chiave: "formato",
                tipo: Tipo::Scelta(&[
                    ("auto", Testo::FormatoAutomatico),
                    ("cartella", Testo::FormatoCartella),
                    ("cbr", Testo::FormatoCbr),
                ]),
                titolo: Testo::Formato,
                spiegazione: Some(Testo::FormatoSpiegazione),
                predefinito: "auto",
            },
            Voce {
                chiave: "in_primo_piano",
                tipo: Tipo::Spunta,
                titolo: Testo::PrimoPiano,
                spiegazione: Some(Testo::PrimoPianoSpiegazione),
                predefinito: "false",
            },
            Voce {
                chiave: "cookie_ehentai",
                tipo: Tipo::Segreto,
                titolo: Testo::Cookie,
                spiegazione: Some(Testo::CookieSpiegazione),
                predefinito: "",
            },
            #[cfg(windows)]
            UNA_COPIA,
        ],
    },
    Programma {
        nome: "Retino",
        id: "io.github.andreae75.retino",
        cartella: "retino",
        gruppo: "Retino",
        categoria: Some(Categoria::Svago),
        descrizione: Testo::DescrizioneRetino,
        voci: if cfg!(windows) {
            &[RIPRENDI_FUMETTO, UNA_COPIA] as &[Voce]
        } else {
            &[RIPRENDI_FUMETTO]
        },
    },
    Programma {
        nome: "Rustabile",
        id: "io.github.andreae75.rustabile",
        cartella: "rustabile",
        gruppo: "Rustabile",
        categoria: Some(Categoria::Svago),
        descrizione: Testo::DescrizioneRustabile,
        voci: &[
            Voce {
                chiave: "trascina_suona",
                tipo: Tipo::Spunta,
                titolo: Testo::TrascinaSuona,
                spiegazione: Some(Testo::TrascinaSuonaSpiegazione),
                predefinito: "true",
            },
            Voce {
                chiave: "riprendi",
                tipo: Tipo::Spunta,
                titolo: Testo::Riprendi,
                spiegazione: Some(Testo::RiprendiSpiegazione),
                predefinito: "true",
            },
            Voce {
                chiave: "casuale",
                tipo: Tipo::Spunta,
                titolo: Testo::Casuale,
                spiegazione: None,
                predefinito: "false",
            },
            Voce {
                chiave: "ripeti",
                tipo: Tipo::Spunta,
                titolo: Testo::Ripeti,
                spiegazione: None,
                predefinito: "false",
            },
        ],
    },
    Programma {
        nome: "Ferry",
        id: "io.github.andreae75.ferry",
        cartella: "ferry",
        gruppo: "Ferry",
        categoria: Some(Categoria::Utilita),
        descrizione: Testo::DescrizioneFerry,
        voci: &[],
    },
    Programma {
        nome: "Portolano",
        id: "io.github.andreae75.portolano",
        cartella: "portolano",
        gruppo: "Portolano",
        categoria: Some(Categoria::Utilita),
        descrizione: Testo::DescrizionePortolano,
        voci: if cfg!(windows) {
            &[FORMATO_PAGINA, UNA_COPIA] as &[Voce]
        } else {
            &[FORMATO_PAGINA]
        },
    },
    Programma {
        nome: "Cannocchiale",
        id: "io.github.andreae75.cannocchiale",
        cartella: "cannocchiale",
        gruppo: "Cannocchiale",
        categoria: Some(Categoria::Utilita),
        descrizione: Testo::DescrizioneCannocchiale,
        voci: if cfg!(windows) { &[UNA_COPIA] } else { &[] },
    },
    Programma {
        nome: "Ambordo",
        id: "io.github.andreae75.ambordo",
        cartella: "ambordo",
        gruppo: "Ambordo",
        categoria: Some(Categoria::Svago),
        descrizione: Testo::DescrizioneAmbordo,
        voci: &[
            Voce {
                chiave: "per_foglio",
                tipo: Tipo::Scelta(&[
                    ("1", Testo::N1),
                    ("2", Testo::N2),
                    ("3", Testo::N3),
                    ("4", Testo::N4),
                    ("5", Testo::N5),
                    ("6", Testo::N6),
                    ("8", Testo::N8),
                    ("10", Testo::N10),
                    ("12", Testo::N12),
                ]),
                titolo: Testo::PerFoglio,
                spiegazione: None,
                predefinito: "6",
            },
            Voce {
                chiave: "numeri",
                tipo: Tipo::Scelta(&[
                    ("serie", Testo::NumeriSerie),
                    ("caso", Testo::NumeriCaso),
                ]),
                titolo: Testo::Numeri,
                spiegazione: Some(Testo::NumeriSpiegazione),
                predefinito: "serie",
            },
            Voce {
                chiave: "spunte",
                tipo: Tipo::Spunta,
                titolo: Testo::Spunte,
                spiegazione: Some(Testo::SpunteSpiegazione),
                predefinito: "false",
            },
            Voce {
                chiave: "apri",
                tipo: Tipo::Spunta,
                titolo: Testo::ApriPdf,
                spiegazione: None,
                predefinito: "true",
            },
            Voce {
                chiave: "cartella",
                tipo: Tipo::Cartella,
                titolo: Testo::CartellaPdf,
                spiegazione: Some(Testo::CartellaPdfSpiegazione),
                predefinito: "",
            },
        ],
    },
    Programma {
        nome: "Periscopio",
        id: "io.github.andreae75.periscopio",
        cartella: "periscopio",
        gruppo: "Periscopio",
        categoria: Some(Categoria::Svago),
        descrizione: Testo::DescrizionePeriscopio,
        voci: if cfg!(windows) {
            &[VOLUME_AVVIO, UNA_COPIA] as &[Voce]
        } else {
            &[VOLUME_AVVIO]
        },
    },
];

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn ogni_scelta_ha_il_suo_predefinito() {
        for p in PROGRAMMI {
            for v in p.voci {
                if let Tipo::Scelta(voci) = v.tipo {
                    assert!(voci.iter().any(|(c, _)| *c == v.predefinito), "{}.{}", p.nome, v.chiave);
                }
            }
        }
    }

    #[test]
    fn senza_file_valgono_i_predefiniti() {
        let ini = Ini::da_file("/non/esiste/impostazioni.ini", "Pescatore");
        let p = &PROGRAMMI[1];
        assert!(p.voci[0].valore(&ini).ends_with("Pictures/Pescatore"));
        assert_eq!(p.voci[1].valore(&ini), "auto");
        assert!(!p.voci[2].spuntata(&ini));
        assert!(PROGRAMMI[3].voci[0].spuntata(&Ini::da_file("/non/esiste", "Rustabile")));
    }

    #[test]
    fn la_lingua_sta_solo_nella_pagina_comune() {
        assert!(PROGRAMMI[0].comune() && PROGRAMMI.iter().skip(1).all(|p| !p.comune()));
        let lingue: Vec<_> =
            PROGRAMMI.iter().filter(|p| p.voci.iter().any(|v| v.chiave == "lingua")).map(|p| p.nome).collect();
        assert_eq!(lingue, ["Rustbox"]);
    }

    #[test]
    fn la_barra_ha_ogni_pagina_una_volta() {
        let righe = righe();
        assert_eq!(righe[0], Riga::Pagina(0));
        let mut pagine: Vec<usize> =
            righe.iter().filter_map(|r| if let Riga::Pagina(n) = r { Some(*n) } else { None }).collect();
        pagine.sort();
        assert_eq!(pagine, (0..PROGRAMMI.len()).collect::<Vec<_>>());
        // Solo la pagina comune è senza categoria, e nessun titolo resta vuoto.
        assert!(PROGRAMMI.iter().all(|p| p.comune() == p.categoria.is_none()));
        for (i, r) in righe.iter().enumerate() {
            if let Riga::Titolo(_) = r {
                assert!(matches!(righe.get(i + 1), Some(Riga::Pagina(_))));
            }
        }
    }

    #[test]
    fn ogni_testo_in_sei_lingue() {
        for l in [Lingua::It, Lingua::En, Lingua::De, Lingua::Es, Lingua::Fr, Lingua::Pt] {
            for testo in testi::TUTTI {
                assert!(!t(*testo, l).is_empty());
            }
        }
    }
}
