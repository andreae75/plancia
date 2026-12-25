# Plancia

Il pannello di controllo di **Rustbox**, una raccolta di programmini in Rust di cui fanno
parte anche [Ferry](https://github.com/andreae75/ferry) (copia e sposta file),
[Rustabile](https://github.com/andreae75/rustabile) (musica) e
[Ambordo](https://github.com/andreae75/ambordo) (cartelle per la tombola).

Raccoglie in una finestra sola le impostazioni dei programmi della raccolta, come
Impostazioni di Sistema: a sinistra l'elenco dei programmi, a destra le impostazioni di
quello scelto e il pulsante **Apri**, che lo avvia.

- Ogni modifica si scrive subito nel file del programma (`impostazioni.ini` nella sua
  cartella di configurazione: `~/Library/Application Support/<programma>/` sul Mac, `%APPDATA%\<programma>\` su Windows). Il file
  si rilegge prima di ogni modifica e si cambia solo la riga toccata: le altre voci
  restano com'erano.
- Se un programma è aperto, le sue impostazioni si vedono ma non si cambiano: alla chiusura
  il programma riscrive il file con le sue. La Plancia se ne accorge da sola e sblocca la
  pagina quando il programma si chiude.
- In cima c'è la pagina **Rustbox**, con le impostazioni comuni a tutti: per ora la lingua.
  Si sceglie lì una volta sola, e ogni programma la usa al posto di quella del Mac.
- L'elenco è diviso in categorie (**Utilità** e **Svago**), scritte in `nucleo/src/lib.rs`.
- ⌘1…⌘9 passano da una pagina all'altra, ⌘O apre il programma scelto.
- **Mostra il file** apre il file delle impostazioni nel Finder.
- Interfaccia in italiano, inglese, tedesco, spagnolo, francese e portoghese: segue la
  lingua comune di Rustbox (o quella del Mac). Per provarne una al volo: `PLANCIA_LINGUA=de` (su Windows `RUSTBOX_LINGUA=de`).

## Com'è fatta

- `nucleo/`: quali programmi ci sono, quali impostazioni hanno, i testi nelle sei lingue.
- `macos/`: la finestra per Mac, AppKit nativo con le crate `objc2`.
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

Su Windows `cargo build --release -p plancia-winui` produce un solo `Plancia.exe`, da mettere
nella stessa cartella degli altri programmi (per esempio `C:\Bin\Rustbox`): l'ingranaggio
dei programmi la cerca lì.

Il codice è scritto con l'aiuto dell'IA (Claude). Licenza MIT.
