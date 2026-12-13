# Plancia

Il pannello di controllo di **Rustbox**, una raccolta di programmini in Rust di cui fanno
parte anche [Ferry](https://github.com/andreae75/ferry) (copia e sposta file) e
[Rustabile](https://github.com/andreae75/rustabile) (musica).

Raccoglie in una finestra sola le impostazioni dei programmi della raccolta, come
Impostazioni di Sistema: a sinistra l'elenco dei programmi, a destra le impostazioni di
quello scelto e il pulsante **Apri**, che lo avvia.

- Ogni modifica si scrive subito nel file del programma (`impostazioni.ini` nella sua
  cartella di configurazione: `~/Library/Application Support/<programma>/` sul Mac,
  `~/.config/<programma>/` su Linux). Il file
  si rilegge prima di ogni modifica e si cambia solo la riga toccata: le altre voci
  restano com'erano.
- Se un programma è aperto, le sue impostazioni si vedono ma non si cambiano: alla chiusura
  il programma riscrive il file con le sue. La Plancia se ne accorge da sola e sblocca la
  pagina quando il programma si chiude.
- In cima c'è la pagina **Rustbox**, con le impostazioni comuni a tutti: per ora la lingua.
  Si sceglie lì una volta sola, e ogni programma la usa al posto di quella del Mac.
- ⌘1…⌘6 (Ctrl+1…6 su Linux) passano da una pagina all'altra, ⌘O (Ctrl+O) apre il programma scelto.
- **Mostra il file** apre il file delle impostazioni nel Finder.
- Interfaccia in italiano, inglese, tedesco, spagnolo, francese e portoghese: segue la
  lingua comune di Rustbox (o quella del Mac). Per provarne una al volo: `PLANCIA_LINGUA=de`.

## Com'è fatta

- `nucleo/`: quali programmi ci sono, quali impostazioni hanno, i testi nelle sei lingue.
- `macos/`: la finestra per Mac, AppKit nativo con le crate `objc2`.
- `gtk/`: la finestra per Linux, GTK4. Il programma da aprire lo cerca tra i comandi (`rustabile`, `ferry`…) e sa se è già aperto guardando i processi.
- La lettura e la scrittura dei file stanno nella libreria comune
  [rustbox](https://github.com/andreae75/rustbox) (`rustbox::impostazioni`).

Per creare l'app e metterla in `~/Applications/Rustbox`:

```sh
macos/crea-app.sh
```

Su Linux (GTK4), per installarla per l'utente in `~/.local`:

```sh
./installa.sh
```

Il codice è scritto con l'aiuto dell'IA (Claude). Licenza MIT.
