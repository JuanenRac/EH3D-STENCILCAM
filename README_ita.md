<!-- =============================================================================
EH3D-STENCILCAM
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-STENCILCAM banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-STENCILCAM
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | 🇮🇹 <b>Italiano</b> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Stencil per pasta saldante dal livello di pasta: aperture, controllo dei rapporti e percorsi di taglio

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Verifica di onestà - cosa funziona oggi:** una libreria Rust e un programma a riga di comando (`eh3d-stencilcam`) con 403 test eseguiti su un computer: trasforma i pad di un livello di pasta in aperture di stencil (ridotte, arrotondate, compensate per il kerf del laser e verificate per il rilascio della pasta) e le scrive come G-code o HP-GL. Ha una finestra (compilata con `--features gui`) che apre un livello pasta e disegna i pad e i percorsi di taglio, e la finestra è stata vista su uno schermo; non è stato provato su una macchina e non è stato verificato su una raccolta di file reali.

---

> **Stato di sicurezza:** questo programma non controlla alcuna macchina e non è un sistema di sicurezza. Ciò che produce deve essere controllato da una persona prima di eseguire qualsiasi cosa su una macchina; nulla di questo ha girato su hardware reale.


## 📋 In breve

| | |
|---|---|
| Versione | `0.2.7` |
| Maturità | Funzionale |
| Test | 403 |
| Stack tecnologico | Rust |
| Su hardware reale | Non provato: nulla di questo ha girato su una macchina |

**Vai a:** [Panoramica](#-panoramica) · [Architettura](#-architettura) · [Avvio rapido](#-avvio-rapido) · [Test](#-test) · [Struttura](#-struttura-del-repository) · [Correlati](#-progetti-correlati)

## 🚦 Stato del progetto

Ogni riga è una parte di questo repository e il semaforo dice a che punto è oggi. È scritta in base a ciò che il repository può mostrare (test, compilazioni, esecuzioni), non a ciò che è previsto.

🟢 Fatto e verificato · 🟡 Funziona, con limiti noti · 🟠 Fatto a metà o non ancora verificato · 🔴 Non fatto o non funzionante

| Area | Stato | Cosa significa qui |
|---|---|---|
| Nucleo | 🟡 | trasforma i pad di un livello di pasta in aperture di stencil (ridotte, arrotondate, compensate per il kerf del laser e verificate per il rilascio della pasta) e le scrive come G-code o HP-GL; provato su un computer con input normali e danneggiati, non con una raccolta di file reali. |
| Riga di comando | 🟡 | `eh3d-stencilcam` esegue le stesse funzioni della libreria e stampa il risultato; ogni errore torna come messaggio e codice di uscita diverso da zero. |
| Test | 🟡 | 403 test passano (`cargo test`), con casi normali, casi limite e input danneggiati, e un laser simulato con un collegamento che perde e danneggia righe a caso (con seme), rinvii, arresto sicuro e ripresa. |
| Sicurezza | 🟡 | Rust sicuro e semplice (`forbid(unsafe_code)`): nulla va in panico con i file ricevuti e un valore errato è un errore con il suo motivo; nessuna revisione indipendente. |
| Finestra | 🟠 | Scritta (egui, `--features gui`): aprire o trascinare un livello pasta, scegliere il materiale, modificare i parametri, vedere i pad e i percorsi di taglio (in rosso le aperture che non rilasceranno la pasta), zoom e spostamento, esportare; la sua logica è testata, ma non è ancora stata vista su uno schermo. |
| Hardware reale | 🔴 | Non provato: nulla di questo è stato eseguito su una macchina. |
| Documentazione | 🟡 | README in otto lingue, il changelog e le due immagini disegnate da `docs/`. |

## 🎯 Panoramica

* **Le aperture** (`src/openings.rs`): ogni pad flashato nel livello di pasta (rettangolare, tondo od ovale, in millimetri qualunque siano le unità del file) è un'apertura; viene ridotta della percentuale del materiale e la linea di taglio è resa più piccola del kerf del laser perché il foro esca della misura chiesta. Uno stencil per il lato inferiore può essere specchiato.
* **I rapporti** (`src/openings.rs`): il rapporto d'aspetto (il lato piccolo sullo spessore del foglio, almeno 1,5) e il rapporto d'area (l'area dell'apertura sull'area delle sue pareti, almeno 0,66) dicono se la pasta uscirà dall'apertura; un'apertura che non li rispetta è segnalata con la sua posizione e `convert` rifiuta di scrivere finché non la si guarda (o `--force`).
* **I percorsi** (`src/output.rs`, `src/profile.rs`): rettangoli arrotondati, cerchi e ovali come percorsi chiusi nell'ordine di un giro al più vicino; G-code per un laser a potenza costante, spento negli spostamenti, o HP-GL a 40 unità al millimetro; profili per Mylar, Kapton e acciaio con spessore, riduzione, raggio degli angoli e kerf come punti di partenza.
* **Una maschera incompleta non viene scritta:** `convert` rifiuta di scrivere il file quando il livello ha pad, piste o regioni che non possono diventare aperture (una regione con un foro o un contorno troppo lungo e, con `polygon_openings = no`, un poligono, una regione che non è un rettangolo o una pista in diagonale), salvo con `--force`. Senza alcuna apertura `convert` non scrive alcun file e termina con 1, anche con `--force`.
* **Un livello forse troncato non viene scritto:** `convert` rifiuta di scrivere anche quando il lettore dubita che le forme siano l'intero livello o ne abbiano la misura (nessun comando di fine, unità supposte o forse in pollici), a meno che non si dia `--force`; la finestra rifiuta allo stesso modo e scrive solo se la casella per scrivere comunque è spuntata.
* **Il livello viene letto dai suoi byte:** `--max-bytes N` rifiuta un file oltre il limite (256 MiB di default); il testo che non è UTF-8 viene letto come Latin-1 con un avviso. Gli avvisi e gli errori del lettore sono stampati con il loro codice stabile e `--hide CODE[,CODE]` omette gli avvisi di quei codici; un errore del lettore conta come una parte persa del livello, quindi `convert` rifiuta salvo con `--force`. Le aperture vengono dal livello come lo compone EH3D-GERBERVIEWER: tutte le copie di uno step and repeat, la polarità chiara sottratta, le aperture a blocco a ogni flash e le aperture con i loro fori e angoli. Un pad che resta con un foro, o con una forma che non è un rettangolo, un cerchio o un oblungo, non è un'apertura, e ciò che non è stato possibile comporre è una nota, quindi `convert` rifiuta di scrivere salvo con `--force`. `--arc-tolerance MM` stabilisce la precisione degli archi, e il rifiuto di un file troppo grande è scritto nella lingua dell'impostazione `language` (quella del sistema in modo predefinito). Un livello con due unità diverse, un secondo formato differente o una parola scritta due volte in un blocco (`units-conflict`, `format-redefined`, `word-repeated`) viene rifiutato allo stesso modo, e anche la finestra mostra queste righe.
* **La finestra avvisa di un livello di cui dubita:** quando il lettore dice che il livello può essere troncato o in altre unità (nessun comando di fine, unità supposte, forse pollici), o il file dice con `.FileFunction` di non essere un livello di pasta, resta un avviso nella barra di stato della finestra; lo stencil viene comunque calcolato. `check` conclude già un livello così come non conclusivo.
* **Una piazzola, un'apertura:** una piazzola che un solo flash di una macro disegna con più forme (per esempio il rettangolo arrotondato scritto come un poligono, quattro cerchi e quattro linee) viene unita in una sola apertura prima del restringimento, della riduzione e del kerf, e gli angoli della piazzola li seguono. Le forme di uno stesso flash che non si toccano restano aperture separate e due flash non vengono mai uniti; un'unione che lascia un foro, che non è un rettangolo, un rettangolo arrotondato, un'asola o un cerchio con i lati paralleli agli assi, o che non si può fare in modo sicuro è una nota e per essa non si apre nulla. `unite_flash_shapes = no` in `stencil.cfg` fa un'apertura di ogni forma, ridotta da sola. Provato solo su livelli sintetici.

## 🧩 Ruolo in EH3D

EH3D-STENCILCAM è un programma della EH3D Fabrication Suite. Funziona come libreria e riga di comando e, compilato con `--features gui`, come finestra con l'aspetto comune agli altri programmi della suite. Legge e scrive file semplici, quindi può essere usato da solo o tra gli altri programmi.

## 🏛️ Architettura

<p align="center">
  <img src="images/architecture.svg" alt="Architettura di EH3D-STENCILCAM: chi lo usa, che cosa contiene e da che cosa dipende" width="100%">
</p>


Come si incastrano le parti di questo repository: chi lo usa, cosa contiene e da cosa dipende. L'immagine è disegnata da `docs/architecture.json` e verificata con il codice.

## 🖼️ Schermate

<p align="center">
  <img src="images/screens/stencilcam-01-window.png" alt="La finestra con il livello di pasta di esempio" width="100%">
</p>

<p align="center"><em>La finestra con il livello di pasta di esempio: i pad, il percorso di taglio di ogni apertura e l'apertura che non rilascerà la pasta, con il suo avviso in basso.</em></p>

## ✨ Funzionalità

* **Libreria e riga di comando:** ogni comando di `eh3d-stencilcam` è una funzione della libreria, così un altro programma della suite può chiamarla senza avviare un processo.
* **Riga di comando rigorosa:** un'opzione scritta male (`--powr`) o una parola in più è un errore che la nomina, non qualcosa da ignorare; altrimenti il programma farebbe la sua uscita con i valori predefiniti.
* **Test con input danneggiati:** i test forniscono anche file vuoti, spazzatura, numeri enormi e file tagliati, e nessuno può andare in panico.
* **Nessuna ipotesi:** un valore privo di senso è un errore che dice quale e perché, mai un risultato che sembra solo giusto.
* **Il programma per il laser non resta mai scritto a metà:** il file G-code o HP-GL si scrive, nella riga di comando e nella finestra, in un file temporaneo accanto a quello vero e vi si rinomina sopra, così un'interruzione o un disco pieno lasciano intero il file precedente e non un programma che si ferma a metà di un taglio. Se fallisce, il temporaneo viene rimosso e l'errore inizia con il codice `file_unwritable` e il nome del file.
* **Nessun codice unsafe:** `#![forbid(unsafe_code)]` nella libreria e nel programma.
* **Il G-code porta l'intestazione standard e un ordine più veloce:** il file inizia con righe di commento per il generatore, le unità e il livello con il suo SHA-256, un rettangolo a spigoli vivi non ha punti ripetuti e l'ordine dei tagli si trova con una griglia, così centomila aperture sono ordinate in un attimo.
* **Un'attesa dopo l'accensione del laser:** `--laser-wait SECONDI` scrive un'attesa `G4` dopo ogni `M3` perché il laser sia alla sua potenza prima che la testa si muova (0 per impostazione predefinita: nessuna attesa); i test rileggono il G-code con il lettore della suite e non trovano alcun avviso né alcun taglio con il laser spento. `--rapid MM_MIN` (o `rapid_mm_min` in `stencil.cfg`, da 100 a 100000, 0 per impostazione predefinita: nessuna stima) è la velocità dei movimenti con il laser spento: `convert` stampa allora il tempo stimato del lavoro in G-code (taglio, attesa del laser e spostamenti; l'accelerazione della macchina non è conteggiata).
* **Il materiale e i suoi valori:** `--material mylar|kapton|steel` sceglie il profilo e `--thickness MM`, `--shrink PERCENT`, `--radius MM` e `--kerf MM` sostituiscono uno dei suoi valori; `--mirror` fa lo stencil del lato inferiore.
* **Collocare lo stencil sul foglio:** `--origin X,Y` porta l'angolo in basso a sinistra delle aperture in X,Y e `--bed LARGHEZZA,ALTEZZA` rifiuta di scrivere quando la testa uscirebbe dal piano, con un punto di un contorno o, in G-code, con l'inizio di un attacco in entrata o la fine di uno in uscita; senza di esse si usano le coordinate della scheda così come sono. La finestra scrive il programma che `convert` scrive con gli stessi valori: ha tra i parametri gli attacchi in entrata e in uscita (anche per forma), l'attesa del laser, le passate, l'origine e il piano, e tralascia un'apertura ripetuta nello stesso posto.
* **Un tratto retto di ingresso e di uscita su ogni taglio:** il G-code inizia e termina ogni contorno con una retta che sta dentro l'apertura, sulla parte che cade, così la bruciatura dell'inizio e della fine non è mai sul bordo né sul foglio che si conserva (0,3 mm ciascuno per impostazione predefinita, `--lead-in MM`, `--lead-out MM` oppure `lead_in_mm` e `lead_out_mm` in `stencil.cfg`; 0 non ne scrive e il programma è quello scritto senza tratti). La retta parte dal primo punto del contorno lungo la bisettrice del suo angolo e non supera mai il centro dell'apertura. Il laser resta spento mentre la testa va all'inizio dell'ingresso, si accende lì (e attende, se richiesto) e si spegne alla fine dell'uscita. In HP-GL non si scrive alcun tratto.
* **Ingresso e uscita per forma:** un'apertura rotonda e una rettangolare possono avere il proprio ingresso e la propria uscita (`--lead-in-round MM`, `--lead-out-round MM`, `--lead-in-rect MM`, `--lead-out-rect MM` oppure `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm` in `stencil.cfg`, da 0 a 5 mm); quella non indicata è la generale `--lead-in` o `--lead-out`, e un'apertura oblunga usa sempre le generali. La stima del tempo conta quelle di ciascuna forma. Vedi `docs/leads-by-form.md`.
* **Ciò che viene rifiutato se non richiesto:** un livello il cui file dice di non essere di pasta, un disegno forse troncato o senza unità e un'apertura dentro un'altra non vengono scritti senza `--force` (la casella «scrivi comunque» della finestra), e `check` non li approva; viene segnalata una pasta inferiore senza `--mirror` o una superiore con esso. Un file che non è un programma di questo strumento si sostituisce solo con `--overwrite`, e mai uno strato o un file di foratura di una scheda. La casella e lo specchio della finestra non passano al livello successivo.
* **Un disegno come ingresso, e velocità, scala del laser e passate in `stencil.cfg`:** un file che termina con `.dxf` viene letto come disegno (i cerchi diventano aperture rotonde e i rettangoli chiusi con i lati sugli assi aperture rettangolari; si legge l'unità del disegno e ogni altra entità è un avviso, per cui `convert` rifiuta di scrivere senza `--force`); `--feed`, `--smax` e `--passes` (`feed_mm_min`, `smax` e `passes` nel file; di default 600 mm/min, 1000 e una passata) fissano la velocità del taglio, il fondo scala della potenza del laser e quante volte si taglia ogni contorno. Provato solo sul computer: nulla è stato tagliato con un laser.
* **Ponti stretti, aperture ripetute e la pasta in `check`:** `--min-web MM` (o `min_web_mm` in `stencil.cfg`, da 0 a 5 mm, 0,1 per impostazione predefinita, 0 per non avvisare) segnala, in `check` e in `convert`, due aperture il cui ponte (il foglio che resta tra loro) è più stretto, o che si toccano o si sovrappongono, e non ferma mai `convert`; due aperture della stessa forma, dimensione e posizione sono un solo foro, quindi la seconda viene lasciata fuori con una nota invece di essere tagliata due volte; `check` stampa quante aperture ci sono di ogni forma e la pasta che contengono (in microlitri) e `check --json` stampa questo e il resto del risultato come un unico oggetto JSON per altri programmi. Provato solo su un computer.
* **Il foglio del magazzino utensili:** `--sheet-file FOGLI.csv --sheet NOME` (o `sheet_file` e `sheet_name` in `stencil.cfg`) prende un foglio dalla tabella dei fogli che esporta il magazzino utensili (`export-sheets-csv`): il suo spessore, la sua riduzione di ogni apertura per lato, il suo kerf (un kerf di 0 prende la larghezza del fascio del laser di `--crib`) e i suoi limiti di rapporto sostituiscono quelli del materiale. Le colonne si trovano dal nome, il file si legge con un limite di dimensione (1 MiB) e di righe, ogni errore nomina la sua riga, e la riga di comando prevale sul foglio e il foglio sul file delle impostazioni. Nessun numero è un valore predefinito di questo programma: un limite di 0 non ne dà nessuno. La finestra mostra il foglio scelto.
* **Un disegno in uscita:** `convert LIVELLO USCITA.dxf` scrive le aperture come le ha lo stencil, cerchi e rettangoli in millimetri, così lo stesso programma le rilegge; un'apertura oblunga è rifiutata a meno che `--force` la lasci fuori, e un file che esiste non viene mai sostituito se non con `--overwrite` (`--create`, il predefinito, lo rifiuta). Nemmeno una piazzola con angoli arrotondati si può disegnare ed è trattata come un'asola. I poligoni (`polygon_openings`) sono scritti dopo come polilinee chiuse dei loro angoli, e un disegno che contiene una tale polilinea è riletto come poligono.
* **La finestra legge `stencil.cfg`, avvisa dei ponti stretti e disegna:** legge il file di impostazioni come `--config` (il pulsante *File di impostazioni...*, un file `.cfg` trascinato su di essa o `gui --config FILE`), con gli stessi intervalli e rifiuti, la lamina che nomina e il tempo stimato; mostra le coppie di aperture il cui ponte è più stretto di `min_web_mm`; e un nome che finisce in `.dxf` riceve il disegno che scrive `convert`, mai sopra un file esistente.
* **Riduzioni, riquadri, pannello e confronto:** `extra_reduction_round_mm`, `extra_reduction_rect_mm`, `extra_reduction_obround_mm` (`--extra-reduction-round`, `-rect`, `-obround`) tolgono più o meno da ogni lato delle aperture di una forma; `windowpane_min_mm`, `windowpane_pane_mm`, `windowpane_web_mm` (`--windowpane-min`, `--windowpane-pane`, `--windowpane-web`) dividono un rettangolo grande in riquadri perché un pad termico non sia un unico foro; `panel_columns`, `panel_rows`, `panel_pitch_x_mm`, `panel_pitch_y_mm` (`--panel CxR`, `--panel-pitch X,Y`) ripetono la scheda. Tutto è spento di serie, sta in `stencil.cfg` e lo segue anche la finestra. `compare LAYER.gtp STENCIL.dxf` dice quali pad non hanno apertura, quali aperture non sono su alcun pad o lo superano (`compare_tolerance_mm`, `--tolerance`) e quanta parte dell'area dei pad è aperta. Provato solo su un computer: non è stata stampata pasta. Le schede di un pannello si possono ruotare: `panel_turn_deg` (`--panel-turn`), `panel_turn_every` (`--panel-turn-every`: all, columns, rows, checker) e `panel_turn_center_x_mm`, `panel_turn_center_y_mm` (`--panel-turn-center X,Y`). La finestra ha un campo per ciascuno di questi valori, e il controllo dei ponti stretti comprende anche i poligoni. `compare` termina con 1 anche quando un pad è aperto meno di `compare_min_open_percent` (40 predefinito, 0 senza minimo). L’uscita di `convert` si sceglie dall’estensione: `.nc`, `.ngc`, `.gcode`, `.gc`, `.tap`, `.cnc`, `.txt` o nessuna per il G-code, `.plt`, `.hpgl`, `.hp` o `.hgl` per un tracciato e `.dxf` per un disegno; ogni altra è rifiutata.

## 🔒 Sicurezza e protezione

| Minaccia | Difesa |
|---|---|
| Un file danneggiato, tagliato o vuoto | nessun panico: i test tagliano un input valido in ogni posizione e forniscono spazzatura |
| Un numero privo di senso (negativo, non finito, assurdamente grande) | rifiutato con un errore che nomina il valore; nulla viene arrotondato in qualcosa di plausibile |
| Uso non sicuro della memoria | Rust sicuro e semplice con `forbid(unsafe_code)` |

**Cosa non è difeso:** un risultato prodotto senza errori non è un risultato verificato. Nulla qui conosce i limiti di una macchina e il programma non ha avuto revisione indipendente. Segnalate una vulnerabilità in privato (vedi [SECURITY.md](SECURITY.md)).

## 🔌 Interfacce

La libreria è `eh3d_stencilcam` (`use eh3d_stencilcam::...`); la riga di comando è `eh3d-stencilcam`. I comandi sono questi; ciascuno stampa il risultato sull'output standard e segnala un errore sull'output di errore con un codice di uscita diverso da zero. Nulla passa dalla rete se non si chiede la modalità server (vedi Configurazione).

L'unica altra connessione è l'avviso di nuova versione della finestra (**Avvisami delle nuove versioni**, spento finché non lo attivate): al massimo una volta al giorno chiede a GitHub l'ultima release e ne controlla il registro firmato; non scarica né installa nulla e non invia nulla su di voi o sui vostri file.

```text
eh3d-stencilcam convert LAYER.gtp|DRAWING.dxf OUT.nc|OUT.plt|OUT.dxf [--material mylar|kapton|steel] [--thickness MM] [--shrink PERCENT] [--radius MM]
                [--kerf MM | --crib FILE.csv --crib-laser NAME] [--sheet-file SHEETS.csv --sheet NAME] [--feed 600] [--smax 1000] [--passes 1] [--laser-wait SECONDS] [--lead-in MM] [--lead-out MM]
                [--lead-in-round MM] [--lead-out-round MM] [--lead-in-rect MM] [--lead-out-rect MM] [--rapid MM_MIN] [--origin X,Y] [--bed WIDTH,HEIGHT] [--config FILE] [--mirror] [--force] [--create | --overwrite] [--to-server]
eh3d-stencilcam check LAYER.gtp|DRAWING.dxf [--material ...] [--thickness MM] [--shrink PERCENT] [--min-web MM] [--sheet-file SHEETS.csv --sheet NAME] [--min-aspect N] [--min-area N] [--region-fit PERCENT] [--json [--to-server]]
eh3d-stencilcam project info FILE.eh3d
eh3d-stencilcam project convert FILE.eh3d [--layer NAME] [--plt] [options of convert]
eh3d-stencilcam config
eh3d-stencilcam server [status] [--config FILE]
eh3d-stencilcam [gui] [LAYER.gtp]
eh3d-stencilcam gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]
convert and check also take [--max-bytes N] [--hide CODE[,CODE]] [--arc-tolerance MM] [--polygons | --no-polygons]
eh3d-stencilcam compare LAYER.gtp STENCIL.dxf [--tolerance MM] [--panel CxR --panel-pitch X,Y] [--mirror] [--json]
convert and check also take [--extra-reduction-round|rect|obround MM] [--windowpane-min MM] [--windowpane-pane MM] [--windowpane-web MM] [--panel CxR] [--panel-pitch X,Y] [--panel-turn DEG] [--panel-turn-every WHICH] [--panel-turn-center X,Y]
```

**Il progetto della suite.** Un file `.eh3d` ha un ramo per ogni programma. `project info FILE.eh3d` mostra i livelli del lavoro (il ramo `manufacturing/`, un pacchetto `.eh3dproj`) e gli stencil tenuti nel progetto; `project convert FILE.eh3d [--layer NOME] [--plt]` trasforma ogni livello pasta del lavoro (o quello nominato) in uno stencil, con le stesse opzioni e gli stessi rifiuti di `convert`, e lo tiene solo nel ramo `stencilcam/`, con una copia del livello e il contenuto del ramo da cui viene. Se poi il lavoro cambia, `project info` avvisa che gli stencil sono superati e termina con 1. Nella finestra, un `.eh3d` trascinato apre i livelli pasta del suo lavoro (il lato superiore e quello inferiore si scelgono da un elenco) e lo stencil si salva nel progetto, e una tabella dei fogli (`.csv`, trascinata o aperta con il suo pulsante) offre i suoi fogli in un elenco. Quando il salvataggio toglierebbe una firma del progetto o del suo ramo, la finestra chiede prima e senza consenso non scrive nulla. La finestra non scrive sopra un progetto che un altro programma ha salvato da quando è stato aperto o salvato in essa, neanche se è stato salvato mentre una domanda attendeva: lo dice e offre di rileggere il progetto (con lo stesso livello se il lavoro lo ha ancora), di salvarne una copia con un altro nome con lo stencil dentro, o di chiudere. Anche il comando `project convert` lo controlla: se un altro programma salva il progetto mentre si preparano gli stencil, non si scrive nulla sopra.

## ⚙️ Configurazione

Un piccolo file di impostazioni, `stencil.cfg` (`chiave = valore`, uno per riga, `#` inizia un commento), contiene ciò che vale la pena regolare: `lead_in_mm` e `lead_out_mm`, la lunghezza del tratto retto di ingresso prima di ogni contorno e di uscita dopo (0,3 mm per impostazione predefinita, da 0 a 5; 0 non ne scrive), e `laser_wait_s`, l'attesa dopo l'accensione del laser (0 per impostazione predefinita, fino a 60). `eh3d-stencilcam config` stampa il file con ogni valore predefinito (`examples/stencil.cfg` è quel file) e `--config FILE` ne legge uno; `--lead-in MM`, `--lead-out MM` e `--laser-wait SECONDI` danno le stesse impostazioni sulla riga di comando e prevalgono sul file. Una chiave sconosciuta, ripetuta o fuori dal suo intervallo è un errore che indica la sua riga. Il resto si passa come argomenti della riga di comando (vedi Interfacce) e ogni valore predefinito è scritto nella guida del comando (`eh3d-stencilcam help`). I limiti fissi sono costanti con nome nel codice, coperte da test. `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm` (con le opzioni `--lead-in-round`, `--lead-out-round`, `--lead-in-rect` e `--lead-out-rect`) indicano ingresso e uscita delle aperture rotonde e di quelle rettangolari; nel file sono scritte come commenti e, se non sono indicate, si usano le generali `lead_in_mm` e `lead_out_mm`. `min_web_mm` (con `--min-web`) è il ponte più stretto tra due aperture di cui non si avvisa (0,1 mm per impostazione predefinita, da 0 a 5; 0 non avvisa). `min_aspect` e `min_area` (con `--min-aspect` e `--min-area`) sono i limiti di rapporto sotto i quali un'apertura non rilascia la pasta (1,5 e 0,66 per impostazione predefinita), e `region_fit_percent` (con `--region-fit`, 0 per impostazione predefinita, fino a 20) apre come quel rettangolo una regione che riempie quasi tutto il suo rettangolo, come un pad con gli angoli tagliati. `--crib FILE.csv --crib-laser NOME` prende il kerf da uno strumento laser del CSV che esporta il magazzino utensili. Un controllo non superato termina con il codice 1, e un errore in ciò che è stato chiesto (un comando, un'opzione o un'impostazione sconosciuti, un valore privo di senso o qualcosa che manca) con il codice 2. `compose_layers` (yes), `step_repeat_max_commands` (1000000), `compose_max_items` (1000000) e `compose_max_cuts` (100000) dicono come un livello viene composto prima di creare le aperture; con `compose_layers = no`, o oltre un limite, ciò che non è disegnato è una nota. `unite_flash_shapes` (yes) unisce le forme di uno stesso flash di una macro in una sola apertura prima di ridurla. `polygon_openings` (yes, con `--polygons` e `--no-polygons`) apre una regione che non è un rettangolo e una pista inclinata seguendone il contorno, con spigoli vivi; `check` misura i loro rapporti della pasta con la larghezza minima, l'area e il bordo, la finestra le mostra e le taglia, e `convert` le scrive come G-code, HP-GL o disegno (una polilinea chiusa dei loro angoli). `polygon_openings = no` le lascia fuori e lo dice. `check` è non conclusivo, e termina con 1, anche quando non trova nulla ma non ha potuto controllare una parte del livello (una forma che non può diventare un'apertura, errori del lettore, un file forse troncato o in altre unità, nessuna apertura): non è superato. `inconclusive_exit_zero = yes` chiude con 0 un controllo di questo tipo, e l'output lo dice ancora.

**Modalità server.** `convert --to-server` conserva sul server EH3D, come artefatto, il G-code (o il tracciato HP-GL) appena scritto, con i valori con cui è stato tagliato, e `check --json --to-server` conserva il risultato del controllo, così gli altri programmi della suite li trovano lì. Il collegamento è l'unico client della suite (`eh3d-serverclient` di EH3D-COMMON) e le sue chiavi stanno nel file delle impostazioni: `server_address` (`host:port`; vuoto significa spento), `server_token` (solo scrittura, mai mostrato), `server_machine`, `server_timeout_s` (da 1 a 120, 15 predefinito), `server_retries` (da 0 a 5, 2 predefinito), `server_mdns` (`off` predefinito) e `server_max_answer_mib` (da 1 a 256, 8 predefinito). I rifiuti del server vengono spiegati dal loro codice nella lingua dell'impostazione `language` (`auto` predefinito, quella del sistema, oppure `en`, `es`, `de`, `fr`, `it`, `ja`, `zh`, `pt`), che dà anche la lingua dei rifiuti tradotti del comando e quella della finestra quando il file viene letto; sceglietela su Windows, dove di solito il sistema non ne indica nessuna. `eh3d-stencilcam server status --config FILE` mostra le impostazioni (il token come `***`) e la risposta del server. Senza indirizzo non viene inviato nulla e il lavoro locale non dipende mai dal server.

## 🚀 Avvio rapido

Serve una toolchain Rust stabile (1.89 o più recente).

```bash
cargo build --release
cargo test
cargo run --release -- check examples/paste.gtp
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/paste.gtp   # a picture of the window
```

Per fare un'immagine della finestra senza aprirla a mano, eseguila con `--shot FILE.png` (anche `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): si apre con quella dimensione, salva il PNG, non conserva impostazioni e si chiude da sola (codice di uscita 0 se il file è stato scritto, 1 se no, 2 per argomenti errati).

## 🧪 Test

La suite ha 403 test (`cargo test`, eseguiti su Windows e Linux nella CI). Verificano i casi normali, i casi limite e gli input danneggiati: file vuoti, spazzatura e file tagliati non causano mai un panico. La CI esegue anche `cargo fmt --check`, `cargo clippy` con gli avvisi come errori e `python -I tools/ci_validate.py`.

## 🏗️ Compilazione e rilascio

La versione sta in `Cargo.toml` e in `eh3d.project.json`; ogni versione ha la sua voce in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilano il programma, `test.bat` / `test.sh` eseguono i test e `run.bat` / `run.sh` lo eseguono con un esempio. Le versioni sono pubblicate su GitHub.

### Download

Ogni versione contiene il programma con la sua finestra per Windows (64 e 32 bit) e Linux (64 bit), come `<nome>-<versione>-<sistema>.zip` (Windows) o `.tar.gz` con il programma, la licenza, il leggimi, l'icona e gli esempi. I file sono costruiti da GitHub Actions, elencati con il loro SHA-256 in `eh3d-release.json` e firmati con la chiave di EH3D. Per controllare un download, confronta il suo hash con il file `.sha256` accanto ad esso (`sha256sum -c`) e verifica la firma con il file `.sig` accanto ad esso (`ssh-keygen -Y verify`). Ogni versione ha anche un file `SHA256SUMS` con lo SHA-256 di tutti i suoi file (`sha256sum -c --ignore-missing SHA256SUMS`); le versioni pubblicate prima dell'aggiunta di questo file non lo hanno.

## 📂 Struttura del repository

<p align="center">
  <img src="images/repository-structure.svg" alt="Struttura del repository EH3D-STENCILCAM" width="100%">
</p>

<details>
<summary>Versione testuale dell'albero</summary>

```text
EH3D-STENCILCAM/
├── src/
│   ├── cli_args.rs                              gli argomenti della riga di comando, lo stesso file in ogni piccola utilità
│   ├── compare.rs                               un disegno di aperture contro il livello di pasta
│   ├── config.rs                                il file delle impostazioni: ingresso e uscita dei tagli e l'attesa del laser
│   ├── crib.rs                                  il kerf del laser e i fogli, dalle tabelle CSV del magazzino
│   ├── dxf_in.rs                                legge un disegno (DXF): cerchi e rettangoli diventano aperture, il resto è un avviso
│   ├── dxf_out.rs                               scrive le aperture come disegno (DXF) di cerchi e rettangoli
│   ├── eh3dfile.rs                              il progetto .eh3d: entrano i livelli pasta del lavoro, gli stencil nel loro ramo
│   ├── gui.rs                                   la finestra (egui, con la funzione gui): disegna lo stato e inoltra ciò che fa la persona
│   ├── lang.rs                                  le parole della finestra nelle otto lingue
│   ├── layer.rs                                 legge un livello dai byte e mostra ciò che dice il lettore tramite il suo codice
│   ├── layout.rs                                riduzione per forma, riquadri e pannello
│   ├── lib.rs                                   la libreria: ciò che usa ogni comando
│   ├── main.rs                                  la riga di comando
│   ├── openings.rs                              una parte della logica
│   ├── output.rs                                una parte della logica
│   ├── polygon.rs                               aperture che seguono un poligono o una pista inclinata
│   ├── profile.rs                               una parte della logica
│   ├── reasons.rs                               i motivi di un rifiuto nella lingua della finestra
│   ├── server.rs                                la modalità server: il risultato del programma conservato sul server EH3D come artefatto
│   ├── sim.rs                                   un laser e un collegamento simulati: righe perse, rinvii, arresto sicuro e ripresa
│   ├── unite.rs                                 unisce le forme di un flash di macro in una piazzola
│   └── window.rs                                lo stato della finestra senza schermo: livello, materiale, parametri, tagli, esportazione e stato
├── tests/
│   ├── fuzz.rs                                  test con seme fisso: file danneggiati, tagli e numeri strani
│   ├── dxf.rs                                   test del disegno DXF, della velocità, della scala del laser e delle passate del taglio
│   ├── estimate.rs                              test del tempo stimato di un lavoro e della velocità rapida delle impostazioni
│   ├── lead_forms.rs                            test di ingresso e uscita per forma dell'apertura e delle loro impostazioni
│   ├── layout.rs                                riduzione per forma, riquadri, pannello, confronto e guida
│   ├── panel_turn.rs                            schede ruotate di un pannello, ponti dei poligoni e la disposizione nella finestra
│   ├── leads.rs                                 test dell'ingresso e dell'uscita retti dei tagli e del file delle impostazioni
│   ├── reading.rs                               test di lettura dei file: il limite di dimensione, testo non UTF-8, avvisi per codice
│   ├── readme.rs                                test che eseguono ciò che promettono il README e gli script run
│   ├── stencil.rs                               test della libreria e della riga di comando
│   ├── strict.rs                                test della riga di comando: opzioni e parole che non conosce
│   ├── atomic_write.rs                          test della scrittura tramite un file temporaneo rinominato
│   ├── window_cli.rs                            test che una compilazione senza la funzione gui resti una riga di comando
│   ├── window_config.rs                         test che confrontano finestra e comando: impostazioni, ponti, disegno
│   ├── reqs.rs                                  test del registro dei requisiti
│   ├── shape_open.rs                            test delle aperture da pad macro, regioni e piste lungo un asse
│   ├── ratio_limits.rs                          test dei limiti di rapporto, dei loro motivi e del codice di uscita 1
│   ├── crib_kerf.rs                             test del kerf dal CSV del magazzino, dei suoi limiti e delle tabelle danneggiate
│   ├── sheets.rs                                test dei fogli del magazzino: lettore, opzioni, impostazioni e finestra
│   ├── dxf_out.rs                               test del disegno delle aperture: rilettura, mai sopra un file
│   ├── project.rs                               test del progetto: rami, superato, riga di comando, finestra e fogli
│   ├── unite.rs                                 test delle piazzole di più forme unite in un'apertura
│   ├── cli.rs                                   test della riga di comando: ciò che viene rifiutato, ciò che viene scritto e i codici di uscita
│   ├── generated_gcode.rs                       test che rileggono il G-code scritto e lo percorrono in modo rigoroso
│   ├── more.rs                                  altri test: i materiali, la lettura di un livello e i tagli
│   ├── placement.rs                             test di `--origin` e `--bed`: dove va lo stencil sul foglio
│   ├── polygon.rs                               test delle aperture che seguono un poligono o una pista inclinata
│   ├── private_corpus.rs                        test dei lettori su una raccolta privata di file di esempio indicata da EH3D_CORPUS
│   ├── open_items.rs                            test di uscite e valori rifiutati, note contate, pasta oblunga e pad quasi chiusi
│   ├── webs.rs                                  test dei ponti tra le aperture, delle aperture ripetute, della pasta contenuta e di `check --json`
│   └── window_program.rs                        test che la finestra scriva lo stesso programma di `convert` con gli stessi valori
├── examples/
│   ├── paste.gtp                                un esempio per provare il programma
│   ├── paste.dxf                                gli stessi pad come disegno (DXF)
│   └── stencil.cfg                              il file delle impostazioni con ogni valore predefinito, come lo stampa `eh3d-stencilcam config`
├── docs/
│   ├── NOT_YET.md                               buone idee fuori da questa versione, con il perché e il quando
│   ├── REQUIREMENTS.md                          il registro dei requisiti: stato, evidenza e test di ciascuno
│   ├── SCOPE.md                                 a cosa serve, cosa non farà e cosa non decide mai
│   ├── STATUS.md                                cosa esiste, cosa manca e cosa è ancora aperto
│   ├── THREAT_MODEL.md                          il modello delle minacce: cosa si protegge, di cosa non ci si fida
│   ├── leads-by-form.md                         ingresso e uscita per forma, con valori calcolati
│   ├── architecture.json                        dati dell'immagine di Architettura
│   ├── structure.json                           dati dell'immagine di Struttura
│   └── THIRD_PARTY_NOTICES                      gli avvisi di terze parti: i crate con cui è costruito il programma e le loro licenze
├── tools/                                       controllo della CI e del README e strumenti per le immagini
├── images/                                      banner e le immagini di Architettura e Struttura del repository
├── .github/                                     workflow di CI e di rilascio, modelli di issue e pull request
├── eh3d.project.json                            manifesto: versione, ruolo, maturità e comando di compilazione
├── Cargo.toml Cargo.lock                        il workspace e le sue dipendenze bloccate
├── rust-toolchain.toml                          la toolchain Rust fissata
├── CHANGELOG.md                                 cosa è cambiato in ogni versione
├── AGENTS.md                                    le regole per chi modifica il repository
├── SECURITY.md SUPPORT.md                       come segnalare una vulnerabilità e dove chiedere
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   come contribuire, codice di condotta e licenza
```

</details>

## 🗺️ Roadmap e limiti noti

**Limiti noti oggi**

* La finestra non è ancora stata vista su uno schermo e non mostra i rapporti di ogni apertura: lo fa `check`.
* Non è stato provato su una macchina né con una raccolta di file reali e non ha avuto revisione indipendente.
* Un pad con un foro non diventa un'apertura (una nota dice perché), un poligono è tagliato con spigoli vivi (il suo ponte con le altre aperture è misurato), i profili dei materiali sono punti di partenza e non c'è taglio a più passate per un foglio d'acciaio.

**Prossimi passi**

* Provarlo con un vero livello di pasta e un laser.
* Vedere la finestra su uno schermo e completarla: una vista dei rapporti di pasta di ogni apertura.
* Provarlo con file reali e con gli altri programmi della suite.

## 🌍 Lingue

Il README e i testi esistono in inglese, spagnolo, francese, italiano, tedesco, cinese, giapponese e portoghese europeo.

## 🔗 Progetti correlati

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): i lettori di Gerber, Excellon e G-code
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): incisione e taglio laser
* [EH3D-GERBERVIEWER](https://github.com/JuanenRac/EH3D-GERBERVIEWER): il visualizzatore dei livelli Gerber
* [EH3D-TOOL-MANAGER](https://github.com/JuanenRac/EH3D-TOOL-MANAGER): il magazzino utensili condiviso dai programmi CAM
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): il controllo del G-code prima che arrivi a una macchina

## 📚 Documentazione

* [Changelog](CHANGELOG.md)
* [Ambito](docs/SCOPE.md): a cosa serve il programma, cosa non farà e cosa non decide mai.
* [Requisiti](docs/REQUIREMENTS.md): il registro delle capacità, lo stato di ciascuna e il test che la mostra.
* [Stato](docs/STATUS.md): cosa esiste, cosa manca e cosa è ancora aperto.
* [Modello delle minacce](docs/THREAT_MODEL.md): cosa protegge il programma, di cosa non si fida e cosa resta aperto.
* [Non ancora](docs/NOT_YET.md): buone idee lasciate fuori da questa versione.
* [Regole per modificare il repository](AGENTS.md): le regole per chi modifica il repository.
* [Dati di architettura e struttura](docs/architecture.json): i dati da cui si disegnano le due immagini.
* [Avvisi di terze parti](docs/THIRD_PARTY_NOTICES): i crate con cui è costruito il programma, le loro licenze e le note di copyright.

## 🤝 Contribuire e comunità

* Prima di una pull request eseguite `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` e `python -I tools/ci_validate.py`: tutto deve passare. Vedi [CONTRIBUTING.md](CONTRIBUTING.md) e il [codice di condotta](CODE_OF_CONDUCT.md).
* Il README esiste in otto lingue: una modifica al testo si fa in tutti e otto i file, e le due immagini sono disegnate da `docs/architecture.json` e `docs/structure.json` con `tools/make_architecture.py` e `tools/make_structure.py`.
* Segnalate una vulnerabilità in privato: [SECURITY.md](SECURITY.md). Domande, idee e segnalazioni: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTORE

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENZA

Software: GPL-3.0-or-later. Vedi [LICENSE](LICENSE). I progetti hardware della suite usano la CERN OHL-S.
