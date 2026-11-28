//! Testi dell'interfaccia in italiano, inglese, tedesco, spagnolo, francese e portoghese.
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
    Pt,
}

fn da_codice(codice: &str) -> Option<Lingua> {
    match codice.get(..2)?.to_ascii_lowercase().as_str() {
        "it" => Some(Lingua::It),
        "en" => Some(Lingua::En),
        "de" => Some(Lingua::De),
        "es" => Some(Lingua::Es),
        "fr" => Some(Lingua::Fr),
        "pt" => Some(Lingua::Pt),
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
    ($($chiave:ident: $it:literal, $en:literal, $de:literal, $es:literal, $fr:literal, $pt:literal;)*) => {
        #[derive(Clone, Copy)]
        pub enum T { $($chiave),* }

        pub fn t(testo: T) -> &'static str {
            let [it, en, de, es, fr, pt] = match testo {
                $(T::$chiave => [$it, $en, $de, $es, $fr, $pt]),*
            };
            match lingua() {
                Lingua::It => it,
                Lingua::En => en,
                Lingua::De => de,
                Lingua::Es => es,
                Lingua::Fr => fr,
                Lingua::Pt => pt,
            }
        }
    };
}

testi! {
    Separatore: ".", ",", ".", ".", "\u{202f}", "\u{202f}";
    Esci: "_Esci", "E_xit", "_Beenden", "_Salir", "_Quitter", "_Sair";
    AggiornaOra: "Aggiorna ora", "Refresh Now", "Jetzt aktualisieren", "Actualizar ahora", "Actualiser maintenant", "Atualizar agora";
    Velocita: "Velocità di aggiornamento", "Update Speed", "Aktualisierungsrate", "Velocidad de actualización", "Vitesse d’actualisation", "Velocidade de atualização";
    Alta: "Alta", "High", "Hoch", "Alta", "Haute", "Alta";
    Normale: "Normale", "Normal", "Normal", "Normal", "Normale", "Normal";
    Bassa: "Bassa", "Low", "Niedrig", "Baja", "Basse", "Baixa";
    Pausa: "In pausa", "Paused", "Angehalten", "En pausa", "En pause", "Em pausa";
    UnGraficoPerCpu: "Un grafico per ogni CPU", "One Graph Per CPU", "Ein Diagramm pro CPU", "Un gráfico por CPU", "Un graphique par UC", "Um gráfico por CPU";
    ThreadKernel: "Mostra i thread del kernel", "Show Kernel Threads", "Kernel-Threads anzeigen", "Mostrar hilos del núcleo", "Afficher les threads du noyau", "Mostrar threads do núcleo";
    Informazioni: "Informazioni su Rusttop", "About Rusttop", "Info über Rusttop", "Acerca de Rusttop", "À propos de Rusttop", "Acerca do Rusttop";
    Descrizione: "Un task manager per Linux semplice, scritto in Rust.", "A simple task manager for Linux, written in Rust.", "Ein einfacher Task-Manager für Linux, in Rust.", "Un administrador de tareas sencillo para Linux, en Rust.", "Un gestionnaire des tâches simple pour Linux, en Rust.", "Um gestor de tarefas simples para Linux, escrito em Rust.";
    Processi: "Processi", "Processes", "Prozesse", "Procesos", "Processus", "Processos";
    Prestazioni: "Prestazioni", "Performance", "Leistung", "Rendimiento", "Performances", "Desempenho";
    Immagine: "Nome immagine", "Image Name", "Abbildname", "Nombre de imagen", "Nom de l’image", "Nome da imagem";
    Pid: "PID", "PID", "PID", "PID", "PID", "PID";
    Utente: "Utente", "User", "Benutzer", "Usuario", "Utilisateur", "Utilizador";
    Cpu: "CPU", "CPU", "CPU", "CPU", "UC", "CPU";
    Memoria: "Memoria", "Mem Usage", "Speicher", "Memoria", "Mémoire", "Memória";
    TerminaProcesso: "_Termina processo", "_End Process", "Prozess _beenden", "_Terminar proceso", "_Terminer le processus", "_Terminar processo";
    ForzaChiusura: "Forza chiusura", "Force Kill", "Sofort beenden", "Forzar cierre", "Forcer l’arrêt", "Forçar fecho";
    DomandaTermina: "Terminare il processo? I dati non salvati possono andare persi.", "End this process? Unsaved data may be lost.", "Prozess beenden? Nicht gespeicherte Daten können verloren gehen.", "¿Terminar el proceso? Se pueden perder datos no guardados.", "Terminer le processus ? Les données non enregistrées peuvent être perdues.", "Terminar o processo? Os dados não guardados podem perder-se.";
    DomandaForza: "Forzare la chiusura? Il processo non potrà salvare nulla.", "Force kill? The process will not be able to save anything.", "Sofort beenden? Der Prozess kann nichts mehr speichern.", "¿Forzar el cierre? El proceso no podrá guardar nada.", "Forcer l’arrêt ? Le processus ne pourra rien enregistrer.", "Forçar o fecho? O processo não poderá guardar nada.";
    Annulla: "Annulla", "Cancel", "Abbrechen", "Cancelar", "Annuler", "Cancelar";
    Menu: "Menu", "Menu", "Menü", "Menú", "Menu", "Menu";
    Impossibile: "Impossibile terminare il processo", "Unable to terminate process", "Prozess kann nicht beendet werden", "No se puede terminar el proceso", "Impossible de terminer le processus", "Não foi possível terminar o processo";
    UsoCpu: "Uso CPU", "CPU Usage", "CPU-Auslastung", "Uso de CPU", "Utilisation UC", "Utilização CPU";
    CronologiaCpu: "Cronologia uso CPU", "CPU Usage History", "Verlauf der CPU-Auslastung", "Historial de uso de CPU", "Historique de l’UC", "Histórico de utilização da CPU";
    UsoMemoria: "Uso memoria", "MEM Usage", "Speicherauslastung", "Uso de memoria", "Mémoire utilisée", "Memória usada";
    CronologiaMemoria: "Cronologia uso memoria", "Memory Usage History", "Verlauf der Speicherauslastung", "Historial de uso de memoria", "Historique de la mémoire", "Histórico de utilização da memória";
    Totali: "Totali", "Totals", "Insgesamt", "Totales", "Total", "Totais";
    Thread: "Thread", "Threads", "Threads", "Subprocesos", "Threads", "Threads";
    FileAperti: "File aperti", "Open Files", "Offene Dateien", "Archivos abiertos", "Fichiers ouverts", "Ficheiros abertos";
    MemoriaFisica: "Memoria fisica", "Physical Memory", "Physischer Speicher", "Memoria física", "Mémoire physique", "Memória física";
    Totale: "Totale", "Total", "Gesamt", "Total", "Total", "Total";
    Disponibile: "Disponibile", "Available", "Verfügbar", "Disponible", "Disponible", "Disponível";
    Cache: "Cache file", "File Cache", "Dateicache", "Caché de archivos", "Cache fichiers", "Cache de ficheiros";
    Swap: "Swap", "Swap", "Swap", "Intercambio", "Échange", "Memória swap";
    Usata: "In uso", "In Use", "Belegt", "En uso", "Utilisé", "Em uso";
    Sistema: "Sistema", "System", "System", "Sistema", "Système", "Sistema";
    Carico: "Carico", "Load", "Last", "Carga", "Charge", "Carga";
    AccesoDa: "Acceso da", "Up Time", "Betriebszeit", "Encendido", "Actif depuis", "Ligado há";
    StatoProcessi: "Processi", "Processes", "Prozesse", "Procesos", "Processus", "Processos";
}
