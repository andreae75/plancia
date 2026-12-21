//! Gli aggiornamenti: il lavoro lo fa `aggiorna-rustbox.ps1`, se c'è nella cartella di Plancia
//! (scarica da GitHub, confronta le versioni, compila). Qui lo si avvia e si legge il risultato.

use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::Command;

/// Niente finestra nera mentre lo script lavora.
const SENZA_FINESTRA: u32 = 0x0800_0000;

#[derive(Clone, Copy, PartialEq)]
pub enum Stato {
    Aggiornato,
    DaAggiornare,
    AppenaAggiornato,
    /// I sorgenti hanno lavori in corso o sono su un altro ramo.
    Saltato,
    Errore,
}

#[derive(Clone)]
pub struct Voce {
    pub nome: String,
    pub installata: String,
    pub github: String,
    pub stato: Stato,
}

pub fn script(cartella: &std::path::Path) -> Option<PathBuf> {
    Some(cartella.join("aggiorna-rustbox.ps1")).filter(|s| s.is_file())
}

/// Controlla soltanto (`compila` falso) o aggiorna, tutti o `solo` un programma.
/// Blocca finché lo script non finisce: va chiamata su un altro thread.
/// In caso di errore restituisce il percorso del registro da guardare.
pub fn esegui(script: PathBuf, compila: bool, solo: Option<String>) -> Result<Vec<Voce>, String> {
    let registro = std::env::temp_dir().join("aggiorna-rustbox.log");
    let mut comando = Command::new("pwsh");
    comando.args(["-NoProfile", "-NonInteractive", "-File"]);
    comando.arg(script).arg("-Dati");
    if !compila {
        comando.arg("-Prova");
    }
    if let Some(nome) = solo {
        comando.args(["-Solo", &nome]);
    }
    let uscita = comando
        .creation_flags(SENZA_FINESTRA)
        .output()
        .map_err(|e| e.to_string())?;
    let testo = String::from_utf8_lossy(&uscita.stdout);
    let _ = std::fs::write(&registro, [&uscita.stdout[..], &uscita.stderr[..]].concat());
    let voci: Vec<Voce> = testo.lines().filter_map(leggi).collect();
    if voci.is_empty() {
        return Err(registro.display().to_string());
    }
    Ok(voci)
}

/// `## <tab> nome <tab> installata <tab> GitHub <tab> esito`
fn leggi(riga: &str) -> Option<Voce> {
    let mut campi = riga.strip_prefix("##\t")?.split('\t');
    let nome = campi.next()?.to_string();
    let installata = campi.next()?.to_string();
    let github = campi.next()?.to_string();
    let esito = campi.next()?.trim_end();
    let stato = if esito == "da compilare" {
        Stato::DaAggiornare
    } else if esito == "AGGIORNATO" {
        Stato::AppenaAggiornato
    } else if esito == "aggiornato" || esito.starts_with("stessa versione") {
        Stato::Aggiornato
    } else if esito.starts_with("SALTATO") {
        Stato::Saltato
    } else {
        Stato::Errore
    };
    Some(Voce {
        nome,
        installata,
        github,
        stato,
    })
}
