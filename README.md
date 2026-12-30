# Plancia

Il pannello di controllo di **Rustbox**, una raccolta di programmini in Rust di cui fanno
parte anche [Ferry](https://github.com/andreae75/ferry) (copia e sposta file),
[Rustabile](https://github.com/andreae75/rustabile) (musica) e
[Ambordo](https://github.com/andreae75/ambordo) (cartelle per la tombola).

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
  Si sceglie lì una volta sola, e ogni programma la usa al posto di quella del sistema.
- Sempre nella pagina **Rustbox** ci sono gli **Aggiornamenti**. Su Linux il controllo parte da
  solo all'apertura: per ogni programma installato con `cargo install` la Plancia ritrova nel
  registro la cartella dei sorgenti e chiede a GitHub se il ramo che segue ha novità. Compaiono
  solo i programmi che chiedono qualcosa (versione nuova, errore, sorgenti con modifiche non
  registrate, che si saltano); chi ha una versione nuova ha anche un pallino blu nella barra
  laterale e la riga **Aggiorna** nella sua pagina. Aggiornare vuol dire `git pull` e
  reinstallare come la prima volta (`installa.sh`, se c'è); quello che succede finisce in
  `~/.cache/plancia/aggiorna.log`. Su Windows lo fa lo script `aggiorna-rustbox.ps1`, se sta
  nella cartella della Plancia.
- Su Linux la pagina di ogni programma che apre file elenca le sue estensioni (`.cbz .cbr`,
  `.pdf`…) e dice quali si aprono con un altro programma; **Associa le estensioni** lo rende
  il programma predefinito per quei file, nel gestore dei file e ovunque.
- L'elenco è diviso in categorie (**Utilità** e **Svago**), scritte in `nucleo/src/lib.rs`, su
  tutti e tre i sistemi. I programmi che esistono solo per Linux (Scandaglio, Timone, Ancora, Clessidra, Rusttop,
  Stiva) compaiono
  solo nella Plancia per Linux.
- ⌘1…⌘9 (Ctrl+1…Ctrl+9 su Linux) passano alle prime nove pagine, nell'ordine della barra
  laterale; ⌘O (Ctrl+O) apre il programma scelto.
- **Mostra il file** apre il file delle impostazioni nel Finder (su Linux nel gestore dei file).
- `--pagina <programma>` apre la Plancia alla pagina di un programma: lo usa l'ingranaggio
  dei programmi (`plancia --pagina retino`).
- Su Linux, accanto al nome di ogni programma c'è in piccolo la versione installata, letta
  dal registro di `cargo install` (`~/.local/.crates.toml` o `~/.cargo/.crates.toml`;
  Ferry la dice lui con `ferry --version`).
- Interfaccia in italiano, inglese, tedesco, spagnolo, francese e portoghese: segue la
  lingua comune di Rustbox (o quella del Mac). Per provarne una al volo: `PLANCIA_LINGUA=de` (su Windows `RUSTBOX_LINGUA=de`).

## I programmi

| Pagina | Che cosa si imposta |
|---|---|
| **Rustbox** | la lingua comune a tutti |
| **Pescatore** | cartella dei download, formato, finestra in primo piano, cookie di E-Hentai; su Windows solo una copia aperta |
| **Retino** | riprendi dalla pagina lasciata; solo una copia aperta (Windows e Linux; su Linux si cambia anche con Retino aperto); su Linux le estensioni dei fumetti |
| **Rustabile** | trascina e suona, riprendi da dove eri, casuale, ripeti |
| **Ferry** | niente per ora: solo Apri |
| **Portolano** | formato della pagina (A4, Letter, A5); su Windows solo una copia aperta |
| **Cannocchiale** | su Linux le estensioni dei PDF; su Windows solo una copia aperta |
| **Riscontro** | colora il codice (anche con Riscontro aperto); Windows e Linux |
| **Ambordo** | cartelle per foglio, numeri in serie o a caso, spunte, apri il PDF, cartella dei PDF |
| **Scandaglio** | niente per ora: solo Apri; solo Linux ([Scandaglio](https://github.com/andreae75/scandaglio): quali cartelle occupano più spazio) |
| **Timone** | niente per ora: solo Apri; solo Linux ([Timone](https://github.com/andreae75/timone): rinomina tanti file insieme) |
| **Ancora** | niente per ora: solo Apri; solo Linux ([Ancora](https://github.com/andreae75/ancora): impronte per controllare le copie) |
| **Clessidra** | minuti di lavoro, di pausa e di pausa lunga, ogni quanti pomodori la pausa lunga, avvio da sola della fase dopo, apertura in miniatura; solo Linux ([Clessidra](https://github.com/andreae75/clessidra): il timer Pomodoro) |
| **Rusttop** | velocità di aggiornamento (alta, normale, bassa, in pausa); solo Linux |
| **Stiva** | riquadro dei documenti nuovi, blocco; per ogni riquadro colore, trasparenza, icone, cartella mostrata, regole e ricerca del riquadro intelligente (solo Linux; si cambia anche con Stiva aperta) |

## Com'è fatta

- `nucleo/`: quali programmi ci sono, quali impostazioni hanno, i testi nelle sei lingue.
- `macos/`: la finestra per Mac, AppKit nativo con le crate `objc2`.
- `gtk/`: la finestra per Linux, GTK4, con la barra laterale divisa in categorie come sul Mac. Il programma da aprire lo cerca tra i comandi (`rustabile`, `ferry`…) e sa se è già aperto guardando i processi; gli aggiornamenti stanno in `gtk/src/aggiorna.rs`.
- `winui/`: la finestra per Windows, WinUI 3 con `windows-reactor`. Le stesse pagine del
  Mac, più «Solo una copia aperta» (comune e per i singoli programmi), i programmi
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

Lo script usa `cargo install`, così la versione resta registrata (e gli aggiornamenti
sanno da dove viene); mette anche il lanciatore, l'icona della Plancia e quelle dei
programmi che su Linux non ne installano una propria.

Su Windows `cargo build --release -p plancia-winui` produce un solo `Plancia.exe`, da mettere
nella stessa cartella degli altri programmi (per esempio `C:\Bin\Rustbox`): l'ingranaggio
dei programmi la cerca lì.

Il codice è scritto con l'aiuto dell'IA (Claude). Licenza MIT.
