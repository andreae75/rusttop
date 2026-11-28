//! La scheda Prestazioni: indicatori a tacche, grafici verdi su nero e i totali.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use gtk::cairo;
use gtk::prelude::*;

use crate::dati::Istantanea;
use crate::lingua::{T, t};
use crate::processi::migliaia;

/// Quanti campioni tiene un grafico.
const STORIA: usize = 240;
/// Distanza in pixel tra un campione e il successivo.
const PASSO: f64 = 3.0;
const GRIGLIA: f64 = 12.0;
// I colori del display di Rustabile.
const FONDO: (f64, f64, f64) = (0.063, 0.071, 0.078);
const VERDE: (f64, f64, f64) = (0.361, 0.941, 0.478);

#[derive(Default)]
struct Serie {
    valori: VecDeque<f64>,
    /// Quanti campioni sono arrivati: fa scorrere la quadrettatura.
    contati: u64,
}

impl Serie {
    fn aggiungi(&mut self, valore: f64) {
        self.valori.push_back(valore);
        if self.valori.len() > STORIA {
            self.valori.pop_front();
        }
        self.contati += 1;
    }
}

#[derive(Clone)]
struct Grafico {
    area: gtk::DrawingArea,
    serie: Rc<RefCell<Serie>>,
}

impl Grafico {
    fn nuovo() -> Self {
        let serie: Rc<RefCell<Serie>> = Rc::default();
        let area = gtk::DrawingArea::new();
        area.set_hexpand(true);
        area.set_vexpand(true);
        area.set_size_request(40, 60);
        area.add_css_class("display");
        area.set_overflow(gtk::Overflow::Hidden);
        let s = serie.clone();
        area.set_draw_func(move |_, cr, larghezza, altezza| {
            disegna_grafico(cr, f64::from(larghezza), f64::from(altezza), &s.borrow());
        });
        Grafico { area, serie }
    }

    fn aggiungi(&self, valore: f64) {
        self.serie.borrow_mut().aggiungi(valore);
        self.area.queue_draw();
    }
}

fn disegna_grafico(cr: &cairo::Context, l: f64, a: f64, serie: &Serie) {
    cr.set_source_rgb(FONDO.0, FONDO.1, FONDO.2);
    let _ = cr.paint();

    cr.set_line_width(1.0);
    cr.set_source_rgba(VERDE.0, VERDE.1, VERDE.2, 0.16);
    let mut y = a - 0.5;
    while y > 0.0 {
        cr.move_to(0.0, y);
        cr.line_to(l, y);
        y -= GRIGLIA;
    }
    let scorrimento = (serie.contati as f64 * PASSO) % GRIGLIA;
    let mut x = l - scorrimento - 0.5;
    while x > 0.0 {
        cr.move_to(x, 0.0);
        cr.line_to(x, a);
        x -= GRIGLIA;
    }
    let _ = cr.stroke();

    cr.set_source_rgb(VERDE.0, VERDE.1, VERDE.2);
    cr.set_line_width(1.5);
    for (i, valore) in serie.valori.iter().rev().enumerate() {
        let x = l - 1.0 - i as f64 * PASSO;
        let y = (a - 1.0) - (a - 2.0) * valore.clamp(0.0, 100.0) / 100.0;
        if i == 0 {
            cr.move_to(x, y);
        } else {
            cr.line_to(x, y);
        }
        if x < 0.0 {
            break;
        }
    }
    let _ = cr.stroke();
}

/// La colonnina a tacche con il valore scritto sotto.
#[derive(Clone)]
struct Indicatore {
    area: gtk::DrawingArea,
    valore: Rc<(Cell<f64>, RefCell<String>)>,
}

impl Indicatore {
    fn nuovo() -> Self {
        let valore: Rc<(Cell<f64>, RefCell<String>)> = Rc::default();
        let area = gtk::DrawingArea::new();
        area.set_size_request(86, 90);
        area.set_vexpand(true);
        area.add_css_class("display");
        area.set_overflow(gtk::Overflow::Hidden);
        let v = valore.clone();
        area.set_draw_func(move |_, cr, larghezza, altezza| {
            let (l, a) = (f64::from(larghezza), f64::from(altezza));
            disegna_indicatore(cr, l, a, v.0.get(), &v.1.borrow());
        });
        Indicatore { area, valore }
    }

    fn mostra(&self, percento: f64, testo: String) {
        self.valore.0.set(percento);
        self.valore.1.replace(testo);
        self.area.queue_draw();
    }
}

fn disegna_indicatore(cr: &cairo::Context, l: f64, a: f64, percento: f64, testo: &str) {
    cr.set_source_rgb(FONDO.0, FONDO.1, FONDO.2);
    let _ = cr.paint();

    let alto = a - 24.0;
    let tacche = (alto / 3.0).floor().max(1.0) as i32;
    let accese = (f64::from(tacche) * percento.clamp(0.0, 100.0) / 100.0).round() as i32;
    let largo = 36.0;
    let sinistra = (l - largo) / 2.0;
    for i in 0..tacche {
        let luce = if i < accese { 1.0 } else { 0.2 };
        cr.set_source_rgba(VERDE.0, VERDE.1, VERDE.2, luce);
        let y = alto - f64::from(i) * 3.0;
        cr.rectangle(sinistra, y, largo / 2.0 - 1.0, 2.0);
        cr.rectangle(sinistra + largo / 2.0, y, largo / 2.0 - 1.0, 2.0);
        let _ = cr.fill();
    }

    cr.set_source_rgb(VERDE.0, VERDE.1, VERDE.2);
    cr.select_font_face(
        "monospace",
        cairo::FontSlant::Normal,
        cairo::FontWeight::Normal,
    );
    cr.set_font_size(11.0);
    if let Ok(misure) = cr.text_extents(testo) {
        cr.move_to((l - misure.width()) / 2.0, a - 6.0);
        let _ = cr.show_text(testo);
    }
}

/// Una sezione: il titolo in grassetto sopra al contenuto.
fn riquadro(titolo: &str, dentro: &impl IsA<gtk::Widget>) -> gtk::Box {
    let sezione = gtk::Box::new(gtk::Orientation::Vertical, 4);
    let etichetta = gtk::Label::new(Some(titolo));
    etichetta.set_xalign(0.0);
    etichetta.add_css_class("heading");
    sezione.append(&etichetta);
    sezione.append(dentro);
    sezione
}

/// Un riquadro di coppie "nome … numero"; restituisce le etichette dei numeri.
fn tabella<const N: usize>(titolo: T, nomi: [T; N]) -> (gtk::Box, [gtk::Label; N]) {
    let griglia = gtk::Grid::new();
    griglia.set_column_spacing(10);
    griglia.set_row_spacing(2);
    let numeri = std::array::from_fn(|i| {
        let nome = gtk::Label::new(Some(t(nomi[i])));
        nome.set_xalign(0.0);
        nome.add_css_class("dim-label");
        let numero = gtk::Label::new(Some("0"));
        numero.set_xalign(1.0);
        numero.set_hexpand(true);
        numero.add_css_class("numeric");
        griglia.attach(&nome, 0, i as i32, 1, 1);
        griglia.attach(&numero, 1, i as i32, 1, 1);
        numero
    });
    let cornice = riquadro(t(titolo), &griglia);
    cornice.set_hexpand(true);
    (cornice, numeri)
}

pub struct Pannello {
    pub contenitore: gtk::Box,
    indicatore_cpu: Indicatore,
    indicatore_memoria: Indicatore,
    cpu_totale: Grafico,
    cpu_singole: Vec<Grafico>,
    gruppo_totale: gtk::Box,
    gruppo_singole: gtk::Grid,
    memoria: Grafico,
    totali: [gtk::Label; 3],
    fisica: [gtk::Label; 3],
    swap: [gtk::Label; 2],
    sistema: [gtk::Label; 2],
}

impl Pannello {
    pub fn nuovo(processori: usize) -> Self {
        let indicatore_cpu = Indicatore::nuovo();
        let indicatore_memoria = Indicatore::nuovo();
        let cpu_totale = Grafico::nuovo();
        let memoria = Grafico::nuovo();

        let gruppo_totale = gtk::Box::new(gtk::Orientation::Horizontal, 0);
        gruppo_totale.append(&cpu_totale.area);
        gruppo_totale.set_visible(false);

        // Fino a quattro in una riga sola, poi su più righe.
        let colonne = if processori <= 4 {
            processori.max(1)
        } else {
            processori.div_ceil(2).min(8)
        };
        let gruppo_singole = gtk::Grid::new();
        gruppo_singole.set_row_spacing(4);
        gruppo_singole.set_column_spacing(4);
        gruppo_singole.set_column_homogeneous(true);
        let cpu_singole: Vec<Grafico> = (0..processori)
            .map(|i| {
                let g = Grafico::nuovo();
                g.area.set_size_request(30, 40);
                gruppo_singole.attach(&g.area, (i % colonne) as i32, (i / colonne) as i32, 1, 1);
                g
            })
            .collect();

        let storia_cpu = gtk::Box::new(gtk::Orientation::Vertical, 0);
        storia_cpu.append(&gruppo_totale);
        storia_cpu.append(&gruppo_singole);
        gruppo_totale.set_vexpand(true);
        gruppo_singole.set_vexpand(true);

        let grafici = gtk::Grid::new();
        grafici.set_row_spacing(10);
        grafici.set_column_spacing(10);
        grafici.set_vexpand(true);
        grafici.attach(&riquadro(t(T::UsoCpu), &indicatore_cpu.area), 0, 0, 1, 1);
        let r = riquadro(t(T::CronologiaCpu), &storia_cpu);
        r.set_hexpand(true);
        grafici.attach(&r, 1, 0, 1, 1);
        grafici.attach(
            &riquadro(t(T::UsoMemoria), &indicatore_memoria.area),
            0,
            1,
            1,
            1,
        );
        grafici.attach(
            &riquadro(t(T::CronologiaMemoria), &memoria.area),
            1,
            1,
            1,
            1,
        );

        let (r_totali, totali) = tabella(T::Totali, [T::StatoProcessi, T::Thread, T::FileAperti]);
        let (r_fisica, fisica) = tabella(T::MemoriaFisica, [T::Totale, T::Disponibile, T::Cache]);
        let (r_swap, swap) = tabella(T::Swap, [T::Totale, T::Usata]);
        let (r_sistema, sistema) = tabella(T::Sistema, [T::Carico, T::AccesoDa]);
        let numeri = gtk::Grid::new();
        numeri.set_row_spacing(12);
        numeri.set_column_spacing(24);
        numeri.set_column_homogeneous(true);
        numeri.attach(&r_totali, 0, 0, 1, 1);
        numeri.attach(&r_fisica, 1, 0, 1, 1);
        numeri.attach(&r_swap, 0, 1, 1, 1);
        numeri.attach(&r_sistema, 1, 1, 1, 1);

        let contenitore = gtk::Box::new(gtk::Orientation::Vertical, 14);
        contenitore.append(&grafici);
        contenitore.append(&numeri);

        Pannello {
            contenitore,
            indicatore_cpu,
            indicatore_memoria,
            cpu_totale,
            cpu_singole,
            gruppo_totale,
            gruppo_singole,
            memoria,
            totali,
            fisica,
            swap,
            sistema,
        }
    }

    pub fn un_grafico_per_cpu(&self, si: bool) {
        self.gruppo_singole.set_visible(si);
        self.gruppo_totale.set_visible(!si);
    }

    pub fn aggiorna(&self, i: &Istantanea) {
        let m = i.memoria;
        let percento_memoria = if m.totale == 0 {
            0.0
        } else {
            m.usata() as f64 * 100.0 / m.totale as f64
        };
        self.indicatore_cpu.mostra(i.cpu, format!("{:.0} %", i.cpu));
        self.indicatore_memoria
            .mostra(percento_memoria, megabyte(m.usata()));
        self.cpu_totale.aggiungi(i.cpu);
        for (grafico, uso) in self.cpu_singole.iter().zip(&i.per_cpu) {
            grafico.aggiungi(*uso);
        }
        self.memoria.aggiungi(percento_memoria);

        let scrivi = |etichette: &[gtk::Label], testi: &[String]| {
            for (e, testo) in etichette.iter().zip(testi) {
                e.set_text(testo);
            }
        };
        scrivi(
            &self.totali,
            &[
                i.processi.len().to_string(),
                migliaia(i.thread),
                migliaia(i.file_aperti),
            ],
        );
        scrivi(
            &self.fisica,
            &[
                megabyte(m.totale),
                megabyte(m.disponibile),
                megabyte(m.cache),
            ],
        );
        scrivi(
            &self.swap,
            &[
                megabyte(m.swap_totale),
                megabyte(m.swap_totale.saturating_sub(m.swap_libero)),
            ],
        );
        scrivi(&self.sistema, &[i.carico.clone(), durata(i.acceso_da)]);
    }
}

pub fn megabyte(byte: u64) -> String {
    format!("{} MB", migliaia(byte / (1024 * 1024)))
}

fn durata(secondi: u64) -> String {
    let (giorni, ore, minuti) = (secondi / 86400, secondi % 86400 / 3600, secondi % 3600 / 60);
    if giorni > 0 {
        format!("{giorni} d {ore:02}:{minuti:02}")
    } else {
        format!("{ore}:{minuti:02}:{:02}", secondi % 60)
    }
}

#[cfg(test)]
mod prove {
    use super::durata;

    #[test]
    fn tempo_di_accensione() {
        assert_eq!(durata(65), "0:01:05");
        assert_eq!(durata(90_061), "1 d 01:01");
    }
}
