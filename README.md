# Rusttop

Un task manager per Linux semplice, scritto in Rust con GTK4: prende il tema di GNOME, come [Rustabile](https://github.com/andreae75/rustabile).

![Icona](data/icons/io.github.andreae75.Rusttop.svg)

- **Processi:** nome, PID, utente, CPU e memoria; si ordina cliccando sulle colonne. **Termina processo** (pulsante o Canc) chiede conferma e manda `SIGTERM`; con il tasto destro, o Maiusc+Canc, **Forza chiusura** (`SIGKILL`). Si possono chiudere solo i propri processi: per quelli degli altri il sistema rifiuta e Rusttop lo dice.
- **Prestazioni:** le colonnine a tacche e i grafici verdi nei riquadri scuri di CPU (uno per processore logico, o uno solo) e memoria, più totali, swap, carico e tempo di accensione.
- **In basso:** numero di processi, uso CPU e memoria.
- **Menu ☰:** velocità di aggiornamento (alta, normale, bassa, in pausa), un grafico per CPU, thread del kernel (nascosti di serie, ma contati nel totale dei processi).
- Interfaccia in italiano, inglese, tedesco, spagnolo, francese e portoghese, secondo la lingua del desktop. Per provarne un'altra: `RUSTTOP_LINGUA=de rusttop`.

La percentuale di CPU di un processo è riferita a tutto il processore (0–100), come nel Task Manager. La memoria è quella residente non condivisa. I dati arrivano da `/proc`; Rusttop non usa la rete e non chiede privilegi.

Manca la scheda "Applicazioni": su GNOME con Wayland un programma normale non può leggere l'elenco delle finestre aperte.

## Scorciatoie

| Azione | Tasti |
|---|---|
| Apri Rusttop (con `--scorciatoia`) | Win+T |
| Aggiorna ora | F5 |
| Termina processo / forza chiusura | Canc / Maiusc+Canc |
| Esci | Ctrl+Q |

## Compilare e installare

Servono Rust (1.88 o più recente) e le librerie di sviluppo di GTK 4.12 o più recente. Su Ubuntu:

```bash
sudo apt install libgtk-4-dev
```

Per installarlo per il proprio utente (senza `sudo`):

```bash
./installa.sh
```

Per assegnargli anche Win+T in GNOME:

```bash
./installa.sh --scorciatoia
```

La scorciatoia si cambia o si toglie da Impostazioni → Tastiera → Scorciatoie personalizzate.

Per costruire invece il pacchetto `.deb` (lo trovi in `dist/`, va fatto sulla versione di Debian o Ubuntu a cui è destinato):

```bash
./pacchetto.sh
```

## Come è scritto

Il codice è scritto con l'aiuto di un'intelligenza artificiale (Claude); le scelte sono di una persona.

## Licenza

MIT. La versione con l'aspetto di Windows NT 4.0 è la [0.1.0](https://github.com/andreae75/rusttop/releases/tag/v0.1.0).
