//! Gli aggiornamenti su Linux. I programmi di Rustbox si installano con `cargo install
//! --path` dai loro sorgenti: il registro di `cargo install` dice per ognuno la versione
//! e la cartella da cui viene. Per ogni cartella si chiede a GitHub (il ramo che segue)
//! se ci sono novità; aggiornare vuol dire `git pull` e reinstallare come la prima volta
//! (`installa.sh` se c'è, altrimenti `cargo install`).
//!
//! Tutto blocca: va chiamato su un altro thread. Comandi e uscite finiscono nel registro.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Copy, PartialEq)]
pub enum Stato {
    Aggiornato,
    DaAggiornare,
    AppenaAggiornato,
    /// I sorgenti hanno modifiche non registrate: non li si tocca.
    Saltato,
    Errore,
}

#[derive(Clone)]
pub struct Voce {
    /// Il comando installato: `rusttop`, `kadarr-finestra`…
    pub comando: String,
    pub installata: String,
    /// La versione sul ramo di GitHub; vuota se non la si è letta.
    pub github: String,
    /// Quante modifiche ci sono su GitHub che i sorgenti non hanno ancora.
    pub nuove: usize,
    pub stato: Stato,
    pub sorgenti: PathBuf,
}

fn casa() -> PathBuf {
    PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
}

pub fn registro() -> PathBuf {
    let cache = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|| casa().join(".cache"));
    cache.join("plancia/aggiorna.log")
}

fn scrivi_registro(testo: &str) {
    let r = registro();
    if let Some(c) = r.parent() {
        let _ = std::fs::create_dir_all(c);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(r) {
        let _ = f.write_all(testo.as_bytes());
    }
}

/// Un comando nella cartella `dove`, con `~/.cargo/bin` nel PATH (dal menu delle app
/// spesso non c'è). Restituisce l'uscita se è andato bene; uscite ed errori vanno nel registro.
fn esegui(dove: &Path, programma: &str, argomenti: &[&str]) -> Result<String, String> {
    let mut path = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect::<Vec<_>>();
    for d in [casa().join(".cargo/bin"), casa().join(".local/bin")] {
        if !path.contains(&d) {
            path.push(d);
        }
    }
    scrivi_registro(&format!("\n$ cd {} && {programma} {}\n", dove.display(), argomenti.join(" ")));
    let uscita = Command::new(programma)
        .args(argomenti)
        .current_dir(dove)
        .env("PATH", std::env::join_paths(path).unwrap_or_default())
        .env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| {
            scrivi_registro(&format!("{e}\n"));
            e.to_string()
        })?;
    let testo = String::from_utf8_lossy(&uscita.stdout).into_owned();
    scrivi_registro(&testo);
    scrivi_registro(&String::from_utf8_lossy(&uscita.stderr));
    if uscita.status.success() {
        Ok(testo)
    } else {
        Err(format!("{programma}: {}", uscita.status))
    }
}

fn git(dove: &Path, argomenti: &[&str]) -> Result<String, String> {
    esegui(dove, "git", argomenti).map(|t| t.trim().to_string())
}

/// I programmi installati dai loro sorgenti: (comando, versione, cartella del pacchetto).
fn installati() -> Vec<(String, String, PathBuf)> {
    let mut tutti = Vec::new();
    for registro in [casa().join(".local/.crates.toml"), casa().join(".cargo/.crates.toml")] {
        let Ok(testo) = std::fs::read_to_string(registro) else { continue };
        // "rusttop 0.3.2 (path+file:///home/…/rusttop)" = ["rusttop"]
        for riga in testo.lines() {
            let Some((pacchetto, comandi)) = riga.split_once(" = ") else { continue };
            let mut parti = pacchetto.trim_matches('"').splitn(3, ' ');
            let (_, Some(versione), Some(fonte)) = (parti.next(), parti.next(), parti.next()) else { continue };
            let Some(cartella) = fonte.strip_prefix("(path+file://").and_then(|f| f.strip_suffix(')')) else {
                continue;
            };
            for comando in comandi.trim_matches(['[', ']']).split(',') {
                let comando = comando.trim().trim_matches('"');
                if !comando.is_empty() && !tutti.iter().any(|(c, _, _): &(String, String, PathBuf)| c == comando) {
                    tutti.push((comando.to_string(), versione.to_string(), PathBuf::from(cartella)));
                }
            }
        }
    }
    tutti
}

/// `version = "…"` in `[package]` o in `[workspace.package]` di un Cargo.toml.
fn versione_in(cargo: &str, sezione: &str) -> Option<String> {
    let mut dentro = false;
    for riga in cargo.lines().map(str::trim) {
        if riga.starts_with('[') {
            dentro = riga == sezione;
        } else if dentro && let Some(resto) = riga.strip_prefix("version") {
            let resto = resto.trim_start();
            if let Some(valore) = resto.strip_prefix('=') {
                return Some(valore.trim().trim_matches('"').to_string());
            }
        }
    }
    None
}

/// La versione del pacchetto sul ramo che i sorgenti seguono.
fn versione_su_github(radice: &Path, relativo: &Path) -> Option<String> {
    let mostra = |file: &Path| git(radice, &["show", &format!("@{{u}}:{}", file.display())]).ok();
    let cargo = mostra(&relativo.join("Cargo.toml"))?;
    versione_in(&cargo, "[package]")
        .filter(|v| !v.is_empty())
        .or_else(|| versione_in(&mostra(Path::new("Cargo.toml"))?, "[workspace.package]"))
}

/// Guarda un programma: scarica da GitHub (senza toccare i sorgenti) e confronta.
fn guarda(comando: String, installata: String, sorgenti: PathBuf) -> Voce {
    let mut v = Voce { comando, installata, github: String::new(), nuove: 0, stato: Stato::Errore, sorgenti };
    let Ok(radice) = git(&v.sorgenti, &["rev-parse", "--show-toplevel"]) else { return v };
    let radice = PathBuf::from(radice);
    let relativo = v.sorgenti.strip_prefix(&radice).unwrap_or(Path::new("")).to_path_buf();
    if git(&radice, &["fetch", "--quiet"]).is_err() {
        return v;
    }
    if git(&radice, &["status", "--porcelain", "--untracked-files=no"]).is_ok_and(|s| !s.is_empty()) {
        v.stato = Stato::Saltato;
    }
    v.nuove = git(&radice, &["rev-list", "--count", "HEAD..@{u}"])
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    v.github = versione_su_github(&radice, &relativo).unwrap_or_default();
    if v.stato != Stato::Saltato {
        v.stato = if v.nuove > 0 || (!v.github.is_empty() && v.github != v.installata) {
            Stato::DaAggiornare
        } else {
            Stato::Aggiornato
        };
    }
    v
}

/// Controlla tutti i programmi installati dai sorgenti.
pub fn controlla() -> Vec<Voce> {
    scrivi_registro(&format!("\n=== Controllo, {:?}\n", std::time::SystemTime::now()));
    installati().into_iter().map(|(c, v, s)| guarda(c, v, s)).collect()
}

/// Aggiorna un programma: `git pull`, poi lo reinstalla.
pub fn aggiorna(v: Voce) -> Voce {
    scrivi_registro(&format!("\n=== Aggiorno {}\n", v.comando));
    let v = guarda(v.comando, v.installata, v.sorgenti);
    if v.stato != Stato::DaAggiornare {
        return v;
    }
    let riuscito = (|| -> Result<(), String> {
        let radice = PathBuf::from(git(&v.sorgenti, &["rev-parse", "--show-toplevel"])?);
        git(&radice, &["pull", "--ff-only", "--quiet"])?;
        // Come la prima installazione: lo script del pacchetto, o quello del progetto.
        let script = [v.sorgenti.join("installa.sh"), radice.join("installa.sh")].into_iter().find(|s| s.is_file());
        match script {
            Some(s) => esegui(s.parent().unwrap_or(&radice), "bash", &[&s.to_string_lossy()]).map(|_| ()),
            None => {
                let destinazione = casa().join(".local");
                esegui(
                    &v.sorgenti,
                    "cargo",
                    &["install", "--force", "--path", ".", "--root", &destinazione.to_string_lossy()],
                )
                .map(|_| ())
            }
        }
    })();
    let mut v = v;
    match riuscito {
        Ok(()) => {
            v.stato = Stato::AppenaAggiornato;
            v.nuove = 0;
            if !v.github.is_empty() {
                v.installata = v.github.clone();
            }
        }
        Err(e) => {
            scrivi_registro(&format!("Errore: {e}\n"));
            v.stato = Stato::Errore;
        }
    }
    v
}

#[cfg(test)]
mod prove {
    /// Fa davvero `git fetch` nei sorgenti: si lancia a mano con `--ignored`.
    #[test]
    #[ignore]
    fn controlla_tutto() {
        for v in super::controlla() {
            let stato = match v.stato {
                super::Stato::Aggiornato => "aggiornato",
                super::Stato::DaAggiornare => "da aggiornare",
                super::Stato::AppenaAggiornato => "appena aggiornato",
                super::Stato::Saltato => "saltato",
                super::Stato::Errore => "errore",
            };
            println!("{} {} / github {} (+{}) {stato} {}", v.comando, v.installata, v.github, v.nuove, v.sorgenti.display());
        }
    }
}
