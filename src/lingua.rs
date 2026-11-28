//! Testi dell'interfaccia in italiano, inglese, tedesco, spagnolo e francese.
//!
//! La lingua segue quella del desktop; per provarne un'altra:
//! `RUSTTOP_LINGUA=de rusttop`.

use std::sync::OnceLock;

#[derive(Clone, Copy)]
enum Lingua {
    It,
    En,
    De,
    Es,
    Fr,
}

fn da_codice(codice: &str) -> Option<Lingua> {
    match codice.get(..2)?.to_ascii_lowercase().as_str() {
        "it" => Some(Lingua::It),
        "en" => Some(Lingua::En),
        "de" => Some(Lingua::De),
        "es" => Some(Lingua::Es),
        "fr" => Some(Lingua::Fr),
        _ => None,
    }
}

fn lingua() -> Lingua {
    static LINGUA: OnceLock<Lingua> = OnceLock::new();
    *LINGUA.get_or_init(|| {
        std::env::var("RUSTTOP_LINGUA")
            .ok()
            .and_then(|v| da_codice(&v))
            .or_else(|| {
                gtk::glib::language_names()
                    .iter()
                    .find_map(|n| da_codice(n))
            })
            .unwrap_or(Lingua::En)
    })
}

macro_rules! testi {
    ($($chiave:ident: $it:literal, $en:literal, $de:literal, $es:literal, $fr:literal;)*) => {
        #[derive(Clone, Copy)]
        pub enum T { $($chiave),* }

        pub fn t(testo: T) -> &'static str {
            let [it, en, de, es, fr] = match testo {
                $(T::$chiave => [$it, $en, $de, $es, $fr]),*
            };
            match lingua() {
                Lingua::It => it,
                Lingua::En => en,
                Lingua::De => de,
                Lingua::Es => es,
                Lingua::Fr => fr,
            }
        }
    };
}

testi! {
    Separatore: ".", ",", ".", ".", "\u{202f}";
    Esci: "_Esci", "E_xit", "_Beenden", "_Salir", "_Quitter";
    AggiornaOra: "Aggiorna ora", "Refresh Now", "Jetzt aktualisieren", "Actualizar ahora", "Actualiser maintenant";
    Velocita: "Velocità di aggiornamento", "Update Speed", "Aktualisierungsrate", "Velocidad de actualización", "Vitesse d’actualisation";
    Alta: "Alta", "High", "Hoch", "Alta", "Haute";
    Normale: "Normale", "Normal", "Normal", "Normal", "Normale";
    Bassa: "Bassa", "Low", "Niedrig", "Baja", "Basse";
    Pausa: "In pausa", "Paused", "Angehalten", "En pausa", "En pause";
    UnGraficoPerCpu: "Un grafico per ogni CPU", "One Graph Per CPU", "Ein Diagramm pro CPU", "Un gráfico por CPU", "Un graphique par UC";
    ThreadKernel: "Mostra i thread del kernel", "Show Kernel Threads", "Kernel-Threads anzeigen", "Mostrar hilos del núcleo", "Afficher les threads du noyau";
    Informazioni: "Informazioni su Rusttop", "About Rusttop", "Info über Rusttop", "Acerca de Rusttop", "À propos de Rusttop";
    Descrizione: "Un task manager per Linux semplice, scritto in Rust.", "A simple task manager for Linux, written in Rust.", "Ein einfacher Task-Manager für Linux, in Rust.", "Un administrador de tareas sencillo para Linux, en Rust.", "Un gestionnaire des tâches simple pour Linux, en Rust.";
    Processi: "Processi", "Processes", "Prozesse", "Procesos", "Processus";
    Prestazioni: "Prestazioni", "Performance", "Leistung", "Rendimiento", "Performances";
    Immagine: "Nome immagine", "Image Name", "Abbildname", "Nombre de imagen", "Nom de l’image";
    Pid: "PID", "PID", "PID", "PID", "PID";
    Utente: "Utente", "User", "Benutzer", "Usuario", "Utilisateur";
    Cpu: "CPU", "CPU", "CPU", "CPU", "UC";
    Memoria: "Memoria", "Mem Usage", "Speicher", "Memoria", "Mémoire";
    TerminaProcesso: "_Termina processo", "_End Process", "Prozess _beenden", "_Terminar proceso", "_Terminer le processus";
    ForzaChiusura: "Forza chiusura", "Force Kill", "Sofort beenden", "Forzar cierre", "Forcer l’arrêt";
    DomandaTermina: "Terminare il processo? I dati non salvati possono andare persi.", "End this process? Unsaved data may be lost.", "Prozess beenden? Nicht gespeicherte Daten können verloren gehen.", "¿Terminar el proceso? Se pueden perder datos no guardados.", "Terminer le processus ? Les données non enregistrées peuvent être perdues.";
    DomandaForza: "Forzare la chiusura? Il processo non potrà salvare nulla.", "Force kill? The process will not be able to save anything.", "Sofort beenden? Der Prozess kann nichts mehr speichern.", "¿Forzar el cierre? El proceso no podrá guardar nada.", "Forcer l’arrêt ? Le processus ne pourra rien enregistrer.";
    Annulla: "Annulla", "Cancel", "Abbrechen", "Cancelar", "Annuler";
    Menu: "Menu", "Menu", "Menü", "Menú", "Menu";
    Impossibile: "Impossibile terminare il processo", "Unable to terminate process", "Prozess kann nicht beendet werden", "No se puede terminar el proceso", "Impossible de terminer le processus";
    UsoCpu: "Uso CPU", "CPU Usage", "CPU-Auslastung", "Uso de CPU", "Utilisation UC";
    CronologiaCpu: "Cronologia uso CPU", "CPU Usage History", "Verlauf der CPU-Auslastung", "Historial de uso de CPU", "Historique de l’UC";
    UsoMemoria: "Uso memoria", "MEM Usage", "Speicherauslastung", "Uso de memoria", "Mémoire utilisée";
    CronologiaMemoria: "Cronologia uso memoria", "Memory Usage History", "Verlauf der Speicherauslastung", "Historial de uso de memoria", "Historique de la mémoire";
    Totali: "Totali", "Totals", "Insgesamt", "Totales", "Total";
    Thread: "Thread", "Threads", "Threads", "Subprocesos", "Threads";
    FileAperti: "File aperti", "Open Files", "Offene Dateien", "Archivos abiertos", "Fichiers ouverts";
    MemoriaFisica: "Memoria fisica", "Physical Memory", "Physischer Speicher", "Memoria física", "Mémoire physique";
    Totale: "Totale", "Total", "Gesamt", "Total", "Total";
    Disponibile: "Disponibile", "Available", "Verfügbar", "Disponible", "Disponible";
    Cache: "Cache file", "File Cache", "Dateicache", "Caché de archivos", "Cache fichiers";
    Swap: "Swap", "Swap", "Swap", "Intercambio", "Échange";
    Usata: "In uso", "In Use", "Belegt", "En uso", "Utilisé";
    Sistema: "Sistema", "System", "System", "Sistema", "Système";
    Carico: "Carico", "Load", "Last", "Carga", "Charge";
    AccesoDa: "Acceso da", "Up Time", "Betriebszeit", "Encendido", "Actif depuis";
    StatoProcessi: "Processi", "Processes", "Prozesse", "Procesos", "Processus";
}
