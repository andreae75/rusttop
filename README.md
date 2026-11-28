# Rusttop

Un task manager per Linux con l'aspetto di quello di Windows NT 4.0, scritto in Rust con GTK4.

![Icona](data/icons/io.github.andreae75.Rusttop.svg)

- **Processi:** nome, PID, utente, CPU e memoria; si ordina cliccando sulle colonne. **Termina processo** (pulsante o Canc) chiede conferma e manda `SIGTERM`; con il tasto destro, o Maiusc+Canc, **Forza chiusura** (`SIGKILL`). Si possono chiudere solo i propri processi: per quelli degli altri il sistema rifiuta e Rusttop lo dice.
- **Prestazioni:** le colonnine a tacche e i grafici verdi su nero di CPU (uno per processore logico, o uno solo) e memoria, più totali, swap, carico e tempo di accensione.
- **Barra di stato:** numero di processi, uso CPU e memoria.
- **Visualizza:** velocità di aggiornamento (alta, normale, bassa, in pausa), un grafico per CPU, thread del kernel (nascosti di serie, ma contati nel totale dei processi).
- Interfaccia in italiano, inglese, tedesco, spagnolo e francese, secondo la lingua del desktop. Per provarne un'altra: `RUSTTOP_LINGUA=de rusttop`.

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

## Licenza

MIT. Il progetto non è collegato a Microsoft; l'aspetto è un omaggio ridisegnato da zero in CSS.
