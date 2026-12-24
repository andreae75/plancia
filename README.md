# Plancia

Il pannello di controllo di **Rustbox**, una raccolta di programmini in Rust di cui fanno
parte anche [Ferry](https://github.com/andreae75/ferry) (copia e sposta file) e
[Rustabile](https://github.com/andreae75/rustabile) (musica).

Raccoglie in una finestra sola le impostazioni dei programmi della raccolta, come
Impostazioni di Sistema: a sinistra l'elenco dei programmi, a destra le impostazioni di
quello scelto e il pulsante **Apri**, che lo avvia.

- Ogni modifica si scrive subito nel file del programma (`impostazioni.ini` nella sua
  cartella di configurazione: `~/Library/Application Support/<programma>/` sul Mac,
  `~/.config/<programma>/` su Linux, `%APPDATA%\<programma>\` su Windows). Il file
  si rilegge prima di ogni modifica e si cambia solo la riga toccata: le altre voci
  restano com'erano.
- Se un programma è aperto, le sue impostazioni si vedono ma non si cambiano: alla chiusura
  il programma riscrive il file con le sue. La Plancia se ne accorge da sola e sblocca la
  pagina quando il programma si chiude.
- In cima c'è la pagina **Rustbox**, con le impostazioni comuni a tutti: per ora la lingua.
  Si sceglie lì una volta sola, e ogni programma la usa al posto di quella del Mac.
- ⌘ più il numero della pagina (Ctrl+1, Ctrl+2… su Linux) passa da una pagina all'altra,
  ⌘O (Ctrl+O) apre il programma scelto.
- **Mostra il file** apre il file delle impostazioni nel Finder (su Linux nel gestore dei file).
- Su Linux, accanto al nome di ogni programma c'è in piccolo la versione installata, letta
  dal registro di `cargo install` (`~/.local/.crates.toml` o `~/.cargo/.crates.toml`;
  Ferry la dice lui con `ferry --version`).
- Interfaccia in italiano, inglese, tedesco, spagnolo, francese e portoghese: segue la
  lingua comune di Rustbox (o quella del Mac). Per provarne una al volo: `PLANCIA_LINGUA=de` (su Windows `RUSTBOX_LINGUA=de`).

## I programmi

| Pagina | Che cosa si imposta |
|---|---|
| **Rustbox** | la lingua comune a tutti |
| **Pescatore** | cartella dei download, formato, finestra in primo piano, cookie di E-Hentai |
| **Retino** | niente per ora: solo Apri |
| **Rustabile** | trascina e suona, riprendi da dove eri, casuale, ripeti |
| **Ferry** | niente per ora: solo Apri |
| **Portolano** | niente per ora: solo Apri |
| **Rusttop** | velocità di aggiornamento (alta, normale, bassa, in pausa) |
| **Stiva** | riquadro dei documenti nuovi, blocco; per ogni riquadro colore, trasparenza, icone, cartella mostrata, regole e ricerca del riquadro intelligente (solo Linux; si cambia anche con Stiva aperta) |

## Com'è fatta

- `nucleo/`: quali programmi ci sono, quali impostazioni hanno, i testi nelle sei lingue.
- `macos/`: la finestra per Mac, AppKit nativo con le crate `objc2`.
- `gtk/`: la finestra per Linux, GTK4. Il programma da aprire lo cerca tra i comandi (`rustabile`, `ferry`…) e sa se è già aperto guardando i processi.
- `winui/`: la finestra per Windows, WinUI 3 con `windows-reactor`. Le stesse pagine del
  Mac, più «Solo una copia aperta» (comune e per Retino e Portolano), i programmi
  predefiniti di Windows e la cartella dei programmi. I programmi aprono Plancia con
  l'ingranaggio, alla loro pagina (`--pagina retino`).
- La lettura e la scrittura dei file stanno nella libreria comune
  [rustbox](https://github.com/andreae75/rustbox) (`rustbox::impostazioni`).

Per creare l'app e metterla in `~/Applications/Rustbox`:

```sh
macos/crea-app.sh
```

Su Linux (GTK4), per installarla per l'utente in `~/.local` (niente sudo):

```sh
./installa.sh
```

Lo script usa `cargo install`, così la versione resta registrata; mette anche il
lanciatore, l'icona della Plancia e quelle dei programmi che su Linux non ne installano
una propria.

Su Windows `cargo build --release -p plancia-winui` produce un solo `Plancia.exe`, da mettere
nella stessa cartella degli altri programmi (per esempio `C:\Bin\Rustbox`): l'ingranaggio
dei programmi la cerca lì.

Il codice è scritto con l'aiuto dell'IA (Claude). Licenza MIT.
