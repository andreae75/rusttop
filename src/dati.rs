//! Lettura di processi, CPU e memoria da `/proc`.
//!
//! Le funzioni che interpretano il testo sono separate dalla lettura dei file,
//! così si provano con dati scritti a mano.

use std::collections::HashMap;
use std::fs;
use std::os::unix::fs::MetadataExt;

/// Un processo com'è in questo momento.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Processo {
    pub pid: i32,
    pub nome: String,
    pub utente: String,
    pub uid: u32,
    /// Percentuale di tutta la CPU (0–100), come nel Task Manager.
    pub cpu: f64,
    /// Memoria residente non condivisa, in byte.
    pub memoria: u64,
    pub thread: u64,
    /// Istante di avvio: con il PID identifica il processo senza equivoci.
    pub avvio: u64,
    pub del_kernel: bool,
    /// Tempo di CPU consumato finora, in tic.
    pub tic: u64,
}

/// Tic di una CPU: quelli passati a lavorare e il totale.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tic {
    pub occupati: u64,
    pub totali: u64,
}

impl Tic {
    /// Percentuale di lavoro tra la lettura `prima` e questa.
    pub fn uso_da(self, prima: Tic) -> f64 {
        let totali = self.totali.saturating_sub(prima.totali);
        if totali == 0 {
            return 0.0;
        }
        let occupati = self.occupati.saturating_sub(prima.occupati);
        (occupati as f64 * 100.0 / totali as f64).min(100.0)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Memoria {
    pub totale: u64,
    pub disponibile: u64,
    pub cache: u64,
    pub swap_totale: u64,
    pub swap_libero: u64,
}

impl Memoria {
    pub fn usata(&self) -> u64 {
        self.totale.saturating_sub(self.disponibile)
    }
}

/// Tutto quello che serve a un aggiornamento della finestra.
#[derive(Default)]
pub struct Istantanea {
    pub processi: Vec<Processo>,
    /// Uso di tutta la CPU e di ogni singolo processore logico.
    pub cpu: f64,
    pub per_cpu: Vec<f64>,
    pub memoria: Memoria,
    pub thread: u64,
    pub file_aperti: u64,
    pub carico: String,
    pub acceso_da: u64,
}

/// Legge `/proc` e ricorda la lettura precedente per calcolare le percentuali.
pub struct Lettore {
    totale: Tic,
    per_cpu: Vec<Tic>,
    /// (pid, avvio) → tic consumati alla lettura precedente.
    processi: HashMap<(i32, u64), u64>,
    utenti: HashMap<u32, String>,
    pagina: u64,
}

impl Lettore {
    pub fn nuovo() -> Self {
        let passwd = fs::read_to_string("/etc/passwd").unwrap_or_default();
        // SAFETY: sysconf non tocca memoria nostra.
        let pagina = unsafe { libc::sysconf(libc::_SC_PAGESIZE) }.max(4096) as u64;
        Lettore {
            totale: Tic::default(),
            per_cpu: Vec::new(),
            processi: HashMap::new(),
            utenti: utenti(&passwd),
            pagina,
        }
    }

    pub fn leggi(&mut self) -> Istantanea {
        let (totale, per_cpu) = tic_cpu(&leggi_testo("/proc/stat"));
        let primo_giro = self.totale.totali == 0;
        let passati = totale.totali.saturating_sub(self.totale.totali);
        let cpu = if primo_giro {
            0.0
        } else {
            totale.uso_da(self.totale)
        };
        let usi = per_cpu
            .iter()
            .enumerate()
            .map(|(i, t)| self.per_cpu.get(i).map_or(0.0, |p| t.uso_da(*p)))
            .collect();

        let mut processi = Vec::new();
        let mut visti = HashMap::new();
        for voce in fs::read_dir("/proc").into_iter().flatten().flatten() {
            let Some(pid) = voce
                .file_name()
                .to_str()
                .and_then(|n| n.parse::<i32>().ok())
            else {
                continue;
            };
            let Some(mut p) = self.processo(pid) else {
                continue; // è finito mentre lo leggevamo
            };
            if let Some(prima) = self.processi.get(&(p.pid, p.avvio))
                && passati > 0
            {
                p.cpu = (p.tic.saturating_sub(*prima) as f64 * 100.0 / passati as f64).min(100.0);
            }
            visti.insert((p.pid, p.avvio), p.tic);
            processi.push(p);
        }

        self.totale = totale;
        self.per_cpu = per_cpu;
        self.processi = visti;

        let file_aperti = leggi_testo("/proc/sys/fs/file-nr")
            .split_whitespace()
            .next()
            .and_then(|n| n.parse().ok())
            .unwrap_or(0);
        Istantanea {
            thread: processi.iter().map(|p| p.thread).sum(),
            processi,
            cpu,
            per_cpu: usi,
            memoria: memoria(&leggi_testo("/proc/meminfo")),
            file_aperti,
            carico: leggi_testo("/proc/loadavg")
                .split_whitespace()
                .take(3)
                .collect::<Vec<_>>()
                .join("  "),
            acceso_da: leggi_testo("/proc/uptime")
                .split(['.', ' '])
                .next()
                .and_then(|n| n.parse().ok())
                .unwrap_or(0),
        }
    }

    fn processo(&self, pid: i32) -> Option<Processo> {
        let cartella = format!("/proc/{pid}");
        let mut p = riga_stat(&fs::read_to_string(format!("{cartella}/stat")).ok()?)?;
        p.uid = fs::metadata(&cartella).ok()?.uid();
        p.utente = self
            .utenti
            .get(&p.uid)
            .cloned()
            .unwrap_or_else(|| p.uid.to_string());
        let comando = fs::read(format!("{cartella}/cmdline")).unwrap_or_default();
        p.nome = nome_intero(&p.nome, &comando);
        let statm = fs::read_to_string(format!("{cartella}/statm")).unwrap_or_default();
        p.memoria = pagine_private(&statm) * self.pagina;
        Some(p)
    }
}

/// Quanti processori logici ci sono.
pub fn processori() -> usize {
    tic_cpu(&leggi_testo("/proc/stat")).1.len()
}

fn leggi_testo(percorso: &str) -> String {
    fs::read_to_string(percorso).unwrap_or_default()
}

/// Istante di avvio del processo `pid`, se esiste ancora.
fn avvio_di(pid: i32) -> Option<u64> {
    riga_stat(&fs::read_to_string(format!("/proc/{pid}/stat")).ok()?).map(|p| p.avvio)
}

/// Chiede al processo di chiudersi (`forza` = non gli lascia scelta).
///
/// Controlla prima che con quel PID ci sia ancora lo stesso processo: mentre si
/// legge la domanda di conferma può essere finito e il numero riassegnato.
pub fn termina(pid: i32, avvio: u64, forza: bool) -> std::io::Result<()> {
    // 0 e i negativi indicano gruppi interi di processi, 1 è il sistema.
    if pid <= 1 || avvio_di(pid) != Some(avvio) {
        return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
    }
    let segnale = if forza { libc::SIGKILL } else { libc::SIGTERM };
    // SAFETY: kill non tocca memoria nostra.
    if unsafe { libc::kill(pid, segnale) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

/// `/proc/PID/stat`. Il nome sta tra parentesi e può contenere spazi e parentesi.
fn riga_stat(testo: &str) -> Option<Processo> {
    let apre = testo.find('(')?;
    let chiude = testo.rfind(')')?;
    let pid = testo[..apre].trim().parse().ok()?;
    let campi: Vec<&str> = testo.get(chiude + 1..)?.split_whitespace().collect();
    // campi[0] è il terzo campo della documentazione (lo stato).
    let numero = |i: usize| campi.get(i).and_then(|c| c.parse::<u64>().ok());
    const THREAD_DEL_KERNEL: u64 = 0x0020_0000;
    Some(Processo {
        pid,
        nome: testo[apre + 1..chiude].to_string(),
        tic: numero(11)? + numero(12)?,
        thread: numero(17)?,
        avvio: numero(19)?,
        del_kernel: numero(6)? & THREAD_DEL_KERNEL != 0,
        ..Processo::default()
    })
}

/// Il kernel tronca il nome a 15 caratteri: se la riga di comando lo completa, usa quella.
fn nome_intero(corto: &str, comando: &[u8]) -> String {
    let primo = comando.split(|b| *b == 0).next().unwrap_or_default();
    let primo = String::from_utf8_lossy(primo);
    let base = primo.rsplit('/').next().unwrap_or_default();
    let base = base.split(' ').next().unwrap_or_default();
    if corto.len() >= 15 && base.starts_with(corto) {
        base.to_string()
    } else {
        corto.to_string()
    }
}

/// Pagine residenti meno quelle condivise, da `/proc/PID/statm`.
fn pagine_private(statm: &str) -> u64 {
    let mut campi = statm
        .split_whitespace()
        .skip(1)
        .map(|c| c.parse::<u64>().unwrap_or(0));
    let residenti = campi.next().unwrap_or(0);
    let condivise = campi.next().unwrap_or(0);
    residenti.saturating_sub(condivise)
}

/// `/proc/stat`: la riga `cpu` (totale) e le righe `cpu0`, `cpu1`…
fn tic_cpu(testo: &str) -> (Tic, Vec<Tic>) {
    let mut totale = Tic::default();
    let mut singole = Vec::new();
    for riga in testo.lines().filter(|r| r.starts_with("cpu")) {
        let mut campi = riga.split_whitespace();
        let nome = campi.next().unwrap_or_default();
        // user nice system idle iowait irq softirq steal; guest è già dentro user.
        let v: Vec<u64> = campi.take(8).map(|c| c.parse().unwrap_or(0)).collect();
        let totali: u64 = v.iter().sum();
        let fermi = v.get(3).unwrap_or(&0) + v.get(4).unwrap_or(&0);
        let tic = Tic {
            occupati: totali - fermi,
            totali,
        };
        if nome == "cpu" {
            totale = tic;
        } else {
            singole.push(tic);
        }
    }
    (totale, singole)
}

/// `/proc/meminfo`, in byte.
fn memoria(testo: &str) -> Memoria {
    let mut m = Memoria::default();
    for riga in testo.lines() {
        let mut campi = riga.split_whitespace();
        let (Some(nome), Some(kib)) = (campi.next(), campi.next()) else {
            continue;
        };
        let byte = kib.parse::<u64>().unwrap_or(0) * 1024;
        match nome {
            "MemTotal:" => m.totale = byte,
            "MemAvailable:" => m.disponibile = byte,
            "Cached:" => m.cache = byte,
            "SwapTotal:" => m.swap_totale = byte,
            "SwapFree:" => m.swap_libero = byte,
            _ => {}
        }
    }
    m
}

/// Nomi degli utenti da `/etc/passwd`.
fn utenti(passwd: &str) -> HashMap<u32, String> {
    passwd
        .lines()
        .filter_map(|riga| {
            let mut campi = riga.split(':');
            let nome = campi.next()?;
            let uid = campi.nth(1)?.parse().ok()?;
            Some((uid, nome.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn stat_con_spazi_e_parentesi_nel_nome() {
        let riga =
            "42 (Web Content (x)) S 1 42 42 0 -1 4194304 10 0 0 0 7 3 0 0 20 0 5 0 999 100 200";
        let p = riga_stat(riga).unwrap();
        assert_eq!(p.pid, 42);
        assert_eq!(p.nome, "Web Content (x)");
        assert_eq!((p.tic, p.thread, p.avvio), (10, 5, 999));
        assert!(!p.del_kernel);
    }

    #[test]
    fn riconosce_i_thread_del_kernel() {
        let riga = "2 (kthreadd) S 0 0 0 0 -1 2129984 0 0 0 0 0 1 0 0 20 0 1 0 5 0 0";
        assert!(riga_stat(riga).unwrap().del_kernel);
    }

    #[test]
    fn cpu_totale_e_singole() {
        let testo = "cpu  10 0 10 70 10 0 0 0 0 0\ncpu0 10 0 10 70 10 0 0 0\nintr 5\n";
        let (totale, singole) = tic_cpu(testo);
        assert_eq!(
            totale,
            Tic {
                occupati: 20,
                totali: 100
            }
        );
        assert_eq!(singole.len(), 1);
        let dopo = Tic {
            occupati: 70,
            totali: 200,
        };
        assert_eq!(dopo.uso_da(totale), 50.0);
        assert_eq!(totale.uso_da(totale), 0.0);
    }

    #[test]
    fn memoria_usata() {
        let m = memoria("MemTotal: 1000 kB\nMemAvailable: 400 kB\nCached: 100 kB\n");
        assert_eq!(m.usata(), 600 * 1024);
        assert_eq!(m.cache, 100 * 1024);
    }

    #[test]
    fn nome_troncato_completato_dalla_riga_di_comando() {
        let comando = b"/usr/libexec/gnome-shell-calendar-server\0--x\0";
        assert_eq!(
            nome_intero("gnome-shell-cal", comando),
            "gnome-shell-calendar-server"
        );
        // Un nome scelto dal programma resta quello.
        assert_eq!(
            nome_intero("Isolated Web Co", b"/usr/lib/firefox/firefox\0"),
            "Isolated Web Co"
        );
        assert_eq!(nome_intero("bash", b""), "bash");
    }

    #[test]
    fn utenti_da_passwd() {
        let u = utenti("root:x:0:0::/root:/bin/sh\nmario:x:1000:1000::/home/mario:/bin/bash\n");
        assert_eq!(u[&1000], "mario");
    }

    #[test]
    fn pagine_non_condivise() {
        assert_eq!(pagine_private("500 300 100 1 0 50 0"), 200);
    }

    #[test]
    fn termina_solo_il_processo_giusto() {
        let mut figlio = std::process::Command::new("sleep")
            .arg("30")
            .spawn()
            .unwrap();
        let pid = figlio.id() as i32;
        let avvio = avvio_di(pid).unwrap();
        assert!(
            termina(pid, avvio + 1, false).is_err(),
            "PID riassegnato: non toccare"
        );
        assert!(figlio.try_wait().unwrap().is_none());
        assert!(termina(0, 0, true).is_err());
        assert!(termina(-1, 0, true).is_err());
        termina(pid, avvio, false).unwrap();
        assert!(!figlio.wait().unwrap().success());
    }
}
