//! La scheda Processi: una griglia che si aggiorna senza perdere la selezione.
//!
//! Ogni riga della lista tiene il suo processo; a ogni giro si cambiano i dati
//! sul posto, si riscrivono le sole celle visibili e si riordina. Così il
//! processo selezionato resta selezionato.

use std::cell::{Cell, Ref, RefCell};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gio, glib};

use crate::dati::Processo;
use crate::lingua::{T, t};

type Scrivi = fn(&Processo) -> String;
type Confronta = fn(&Processo, &Processo) -> Ordering;

fn dati(oggetto: &glib::Object) -> Ref<'_, Processo> {
    oggetto
        .downcast_ref::<glib::BoxedAnyObject>()
        .expect("riga di processo")
        .borrow()
}

/// Una cella sullo schermo: l'etichetta, la riga che mostra e come scriverla.
struct Visibile {
    etichetta: gtk::Label,
    riga: glib::Object,
    scrivi: Scrivi,
}

pub struct Griglia {
    pub contenitore: gtk::ScrolledWindow,
    pub vista: gtk::ColumnView,
    scelta: gtk::SingleSelection,
    elenco: gio::ListStore,
    visibili: Rc<RefCell<HashMap<usize, Visibile>>>,
    kernel: Cell<bool>,
    /// Vero mentre riordiniamo noi, per un aggiornamento dei dati.
    aggiornando: Rc<Cell<bool>>,
}

impl Griglia {
    pub fn nuova() -> Self {
        let elenco = gio::ListStore::new::<glib::BoxedAnyObject>();
        let vista = gtk::ColumnView::new(None::<gtk::SingleSelection>);
        vista.add_css_class("processi");
        vista.add_css_class("data-table");
        let visibili: Rc<RefCell<HashMap<usize, Visibile>>> = Rc::default();

        let colonne: [(T, f32, i32, Scrivi, Confronta); 5] = [
            (
                T::Immagine,
                0.0,
                -1,
                |p| p.nome.clone(),
                |a, b| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()),
            ),
            (
                T::Pid,
                1.0,
                70,
                |p| p.pid.to_string(),
                |a, b| a.pid.cmp(&b.pid),
            ),
            (
                T::Utente,
                0.0,
                100,
                |p| p.utente.clone(),
                |a, b| a.utente.cmp(&b.utente),
            ),
            (
                T::Cpu,
                1.0,
                60,
                |p| format!("{:.0}", p.cpu),
                |a, b| a.cpu.total_cmp(&b.cpu),
            ),
            (
                T::Memoria,
                1.0,
                100,
                |p| format!("{} K", migliaia(p.memoria / 1024)),
                |a, b| a.memoria.cmp(&b.memoria),
            ),
        ];
        let mut per_cpu = None;
        for (titolo, allineamento, larghezza, scrivi, confronta) in colonne {
            let fabbrica = gtk::SignalListItemFactory::new();
            fabbrica.connect_setup(move |_, oggetto| {
                let cella = oggetto.downcast_ref::<gtk::ListItem>().expect("cella");
                let etichetta = gtk::Label::new(None);
                etichetta.set_xalign(allineamento);
                etichetta.set_ellipsize(gtk::pango::EllipsizeMode::End);
                cella.set_child(Some(&etichetta));
            });
            let registro = visibili.clone();
            fabbrica.connect_bind(move |_, oggetto| {
                let cella = oggetto.downcast_ref::<gtk::ListItem>().expect("cella");
                let (Some(riga), Some(etichetta)) =
                    (cella.item(), cella.child().and_downcast::<gtk::Label>())
                else {
                    return;
                };
                etichetta.set_text(&scrivi(&dati(&riga)));
                registro.borrow_mut().insert(
                    cella.as_ptr() as usize,
                    Visibile {
                        etichetta,
                        riga,
                        scrivi,
                    },
                );
            });
            let registro = visibili.clone();
            fabbrica.connect_unbind(move |_, oggetto| {
                let cella = oggetto.downcast_ref::<gtk::ListItem>().expect("cella");
                registro.borrow_mut().remove(&(cella.as_ptr() as usize));
            });

            let colonna = gtk::ColumnViewColumn::new(Some(t(titolo)), Some(fabbrica));
            let ordine = gtk::CustomSorter::new(move |a, b| {
                let (a, b) = (dati(a), dati(b));
                // A parità, per PID: le righe uguali non saltano in giro.
                confronta(&a, &b).then(a.pid.cmp(&b.pid)).into()
            });
            colonna.set_sorter(Some(&ordine));
            if larghezza < 0 {
                colonna.set_expand(true);
            } else {
                colonna.set_fixed_width(larghezza);
            }
            colonna.set_resizable(true);
            vista.append_column(&colonna);
            if matches!(titolo, T::Cpu) {
                per_cpu = Some(colonna);
            }
        }

        let ordinati = gtk::SortListModel::new(Some(elenco.clone()), vista.sorter());
        let scelta = gtk::SingleSelection::builder()
            .model(&ordinati)
            .autoselect(false)
            .can_unselect(true)
            .build();
        vista.set_model(Some(&scelta));
        vista.sort_by_column(per_cpu.as_ref(), gtk::SortType::Descending);

        // Scegliendo un altro ordine si riparte dall'inizio della lista.
        let aggiornando: Rc<Cell<bool>> = Rc::default();
        if let Some(ordine) = vista.sorter() {
            let nostro = aggiornando.clone();
            let griglia = vista.downgrade();
            ordine.connect_changed(move |_, _| {
                if !nostro.get()
                    && let Some(g) = griglia.upgrade()
                    && g.model().is_some_and(|m| m.n_items() > 0)
                {
                    g.scroll_to(0, None, gtk::ListScrollFlags::NONE, None);
                }
            });
        }

        let contenitore = gtk::ScrolledWindow::builder()
            .child(&vista)
            .vexpand(true)
            .overlay_scrolling(false)
            .build();

        Griglia {
            contenitore,
            vista,
            scelta,
            elenco,
            visibili,
            kernel: Cell::new(false),
            aggiornando,
        }
    }

    pub fn mostra_kernel(&self, si: bool) {
        self.kernel.set(si);
    }

    pub fn aggiorna(&self, processi: &[Processo]) {
        let mut nuovi: HashMap<(i32, u64), &Processo> = processi
            .iter()
            .filter(|p| self.kernel.get() || !p.del_kernel)
            .map(|p| ((p.pid, p.avvio), p))
            .collect();

        // Dal fondo, così le posizioni ancora da guardare non si spostano.
        for i in (0..self.elenco.n_items()).rev() {
            let Some(riga) = self.elenco.item(i).and_downcast::<glib::BoxedAnyObject>() else {
                continue;
            };
            let chiave = {
                let p = riga.borrow::<Processo>();
                (p.pid, p.avvio)
            };
            match nuovi.remove(&chiave) {
                Some(p) => *riga.borrow_mut::<Processo>() = p.clone(),
                None => self.elenco.remove(i),
            }
        }
        let aggiunti: Vec<glib::BoxedAnyObject> = nuovi
            .into_values()
            .map(|p| glib::BoxedAnyObject::new(p.clone()))
            .collect();
        self.elenco.extend_from_slice(&aggiunti);

        for cella in self.visibili.borrow().values() {
            cella
                .etichetta
                .set_text(&(cella.scrivi)(&dati(&cella.riga)));
        }
        // Riordinando, GTK scorrerebbe per seguire la riga che stava in cima:
        // invece la vista deve restare dov'è, con i primi in alto.
        let scorrimento = self.contenitore.vadjustment();
        let dove = scorrimento.value();
        if let Some(ordine) = self.vista.sorter() {
            self.aggiornando.set(true);
            ordine.changed(gtk::SorterChange::Different);
            self.aggiornando.set(false);
        }
        // Spostarsi di un pixel e tornare fa dimenticare a GTK la vecchia riga.
        scorrimento.set_value(if dove >= 1.0 { dove - 1.0 } else { dove + 1.0 });
        scorrimento.set_value(dove);
    }

    pub fn selezionato(&self) -> Option<Processo> {
        self.scelta.selected_item().map(|o| dati(&o).clone())
    }

    /// Seleziona la riga nel punto (x, y) della griglia; falso se lì non ce n'è una.
    pub fn seleziona_in(&self, x: f64, y: f64) -> bool {
        let Some(mut sotto) = self.vista.pick(x, y, gtk::PickFlags::DEFAULT) else {
            return false;
        };
        // Si risale fino a un'etichetta di cella, o alla cella che la contiene.
        loop {
            let visibili = self.visibili.borrow();
            let riga = visibili
                .values()
                .find(|c| {
                    c.etichetta.upcast_ref::<gtk::Widget>() == &sotto
                        || c.etichetta.parent().as_ref() == Some(&sotto)
                })
                .map(|c| c.riga.clone());
            drop(visibili);
            if let Some(riga) = riga {
                let posizione = (0..self.scelta.n_items())
                    .find(|i| self.scelta.item(*i).as_ref() == Some(&riga));
                return posizione.map(|i| self.scelta.set_selected(i)).is_some();
            }
            match sotto.parent() {
                Some(sopra) if sopra != *self.vista.upcast_ref::<gtk::Widget>() => sotto = sopra,
                _ => return false,
            }
        }
    }

    pub fn quando_cambia_la_scelta(&self, fai: impl Fn(bool) + 'static) {
        self.scelta
            .connect_selected_item_notify(move |s| fai(s.selected_item().is_some()));
    }
}

/// 1234567 → "1.234.567", col separatore delle migliaia della lingua.
pub fn migliaia(n: u64) -> String {
    let separatore = t(T::Separatore).chars().next().unwrap_or('.');
    raggruppa(n, separatore)
}

fn raggruppa(n: u64, separatore: char) -> String {
    let cifre = n.to_string();
    let mut testo = String::new();
    for (i, c) in cifre.chars().enumerate() {
        if i > 0 && (cifre.len() - i).is_multiple_of(3) {
            testo.push(separatore);
        }
        testo.push(c);
    }
    testo
}

#[cfg(test)]
mod prove {
    use super::raggruppa;

    #[test]
    fn migliaia_separate() {
        assert_eq!(raggruppa(0, '.'), "0");
        assert_eq!(raggruppa(999, '.'), "999");
        assert_eq!(raggruppa(1000, '.'), "1.000");
        assert_eq!(raggruppa(1234567, ','), "1,234,567");
    }
}
