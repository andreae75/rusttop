//! Rusttop: un task manager per Linux, semplice.

mod dati;
mod lingua;
mod prestazioni;
mod processi;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};

use crate::dati::{Lettore, Processo};
use crate::lingua::{T, t};
use crate::prestazioni::Pannello;
use crate::processi::Griglia;

pub const ID: &str = "io.github.andreae75.Rusttop";

struct Stato {
    finestra: gtk::ApplicationWindow,
    lettore: RefCell<Lettore>,
    griglia: Griglia,
    pannello: Pannello,
    barra: [gtk::Label; 3],
    timer: RefCell<Option<glib::SourceId>>,
}

impl Stato {
    fn aggiorna(&self) {
        let i = self.lettore.borrow_mut().leggi();
        self.griglia.aggiorna(&i.processi);
        self.pannello.aggiorna(&i);
        self.barra[0].set_text(&format!("{}: {}", t(T::StatoProcessi), i.processi.len()));
        self.barra[1].set_text(&format!("{}: {:.0}%", t(T::UsoCpu), i.cpu));
        self.barra[2].set_text(&format!(
            "{}: {} / {}",
            t(T::Memoria),
            prestazioni::megabyte(i.memoria.usata()),
            prestazioni::megabyte(i.memoria.totale),
        ));
    }

    /// Millisecondi tra due letture; 0 = in pausa.
    fn velocita(self: &Rc<Self>, millisecondi: u64) {
        if let Some(vecchio) = self.timer.take() {
            vecchio.remove();
        }
        if millisecondi == 0 {
            return;
        }
        let debole = Rc::downgrade(self);
        let nuovo = glib::timeout_add_local(Duration::from_millis(millisecondi), move || {
            match debole.upgrade() {
                Some(stato) => {
                    stato.aggiorna();
                    glib::ControlFlow::Continue
                }
                None => glib::ControlFlow::Break,
            }
        });
        self.timer.replace(Some(nuovo));
    }

    /// Chiede conferma e poi chiude il processo selezionato.
    fn termina(self: &Rc<Self>, forza: bool) {
        let Some(Processo {
            pid, nome, avvio, ..
        }) = self.griglia.selezionato()
        else {
            return;
        };
        let domanda = if forza {
            T::DomandaForza
        } else {
            T::DomandaTermina
        };
        let debole = Rc::downgrade(self);
        let fai = move || {
            let Some(stato) = debole.upgrade() else {
                return;
            };
            if let Err(errore) = dati::termina(pid, avvio, forza) {
                gtk::AlertDialog::builder()
                    .modal(true)
                    .message(t(T::Impossibile))
                    .detail(format!("PID {pid}: {errore}"))
                    .build()
                    .show(Some(&stato.finestra));
            }
            // Un attimo di tempo perché il processo se ne vada, poi si rilegge.
            glib::timeout_add_local_once(Duration::from_millis(300), move || stato.aggiorna());
        };
        let conferma = if forza {
            T::ForzaChiusura
        } else {
            T::TerminaProcesso
        };
        // La scelta predefinita, anche con Esc, è Annulla.
        gtk::AlertDialog::builder()
            .modal(true)
            .message(format!("{nome} (PID {pid})"))
            .detail(t(domanda))
            .buttons([t(T::Annulla), &t(conferma).replace('_', "")])
            .cancel_button(0)
            .default_button(0)
            .build()
            .choose(
                Some(&self.finestra),
                gio::Cancellable::NONE,
                move |scelta| {
                    if scelta == Ok(1) {
                        fai();
                    }
                },
            );
    }
}

fn pulsante_menu() -> gtk::MenuButton {
    let modello = gio::Menu::new();

    let aggiornamento = gio::Menu::new();
    aggiornamento.append(Some(t(T::AggiornaOra)), Some("win.aggiorna"));
    let velocita = gio::Menu::new();
    for (nome, valore) in [
        (T::Alta, "500"),
        (T::Normale, "1000"),
        (T::Bassa, "4000"),
        (T::Pausa, "0"),
    ] {
        velocita.append(Some(t(nome)), Some(&format!("win.velocita::{valore}")));
    }
    aggiornamento.append_submenu(Some(t(T::Velocita)), &velocita);
    modello.append_section(None, &aggiornamento);

    let scelte = gio::Menu::new();
    scelte.append(Some(t(T::UnGraficoPerCpu)), Some("win.per-cpu"));
    scelte.append(Some(t(T::ThreadKernel)), Some("win.kernel"));
    modello.append_section(None, &scelte);

    let generale = gio::Menu::new();
    generale.append(Some(t(T::Informazioni)), Some("win.informazioni"));
    generale.append(Some(t(T::Esci)), Some("app.esci"));
    modello.append_section(None, &generale);

    let menu = gtk::MenuButton::new();
    menu.set_icon_name("open-menu-symbolic");
    menu.set_tooltip_text(Some(t(T::Menu)));
    menu.add_css_class("flat");
    menu.set_primary(true);
    menu.set_menu_model(Some(&modello));
    menu
}

fn azione(stato: &Rc<Stato>, nome: &str, fai: impl Fn(&Rc<Stato>) + 'static) {
    let a = gio::SimpleAction::new(nome, None);
    let debole = Rc::downgrade(stato);
    a.connect_activate(move |_, _| {
        if let Some(s) = debole.upgrade() {
            fai(&s);
        }
    });
    stato.finestra.add_action(&a);
}

/// Una voce di menu con la spunta.
fn interruttore(stato: &Rc<Stato>, nome: &str, acceso: bool, fai: impl Fn(&Stato, bool) + 'static) {
    let a = gio::SimpleAction::new_stateful(nome, None, &acceso.to_variant());
    let debole = Rc::downgrade(stato);
    a.connect_activate(move |a, _| {
        let nuovo = !a.state().and_then(|v| v.get::<bool>()).unwrap_or(false);
        a.set_state(&nuovo.to_variant());
        if let Some(s) = debole.upgrade() {
            fai(&s, nuovo);
        }
    });
    stato.finestra.add_action(&a);
}

fn costruisci(app: &gtk::Application) {
    if let Some(finestra) = app.active_window() {
        finestra.present();
        return;
    }
    let finestra = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Rusttop")
        .default_width(560)
        .default_height(620)
        .build();

    let lettore = Lettore::nuovo();
    let processori = dati::processori();
    let griglia = Griglia::nuova();
    let pannello = Pannello::nuovo(processori);

    let schede = gtk::Stack::new();
    schede.set_vexpand(true);
    schede.add_titled(&griglia.contenitore, Some("processi"), t(T::Processi));
    pannello.contenitore.add_css_class("pagina");
    schede.add_titled(
        &pannello.contenitore,
        Some("prestazioni"),
        t(T::Prestazioni),
    );

    let intestazione = gtk::HeaderBar::new();
    // L'icona la mettiamo noi: senza questo, con "icon" nella disposizione dei
    // pulsanti di GNOME ne comparirebbero due.
    intestazione.set_decoration_layout(Some(":minimize,maximize,close"));
    // L'icona di Rusttop in alto a sinistra, come in Rustabile.
    let icona = gtk::Image::from_icon_name(ID);
    icona.set_pixel_size(20);
    icona.set_margin_start(4);
    intestazione.pack_start(&icona);
    let selettore = gtk::StackSwitcher::new();
    selettore.set_stack(Some(&schede));
    intestazione.set_title_widget(Some(&selettore));
    intestazione.pack_end(&pulsante_menu());
    finestra.set_titlebar(Some(&intestazione));

    // In basso: i numeri a sinistra, "Termina processo" a destra.
    let sotto = gtk::ActionBar::new();
    let barra: [gtk::Label; 3] = std::array::from_fn(|_| {
        let etichetta = gtk::Label::new(None);
        etichetta.set_margin_start(6);
        etichetta.set_ellipsize(gtk::pango::EllipsizeMode::End);
        etichetta.add_css_class("caption");
        etichetta.add_css_class("dim-label");
        etichetta.add_css_class("numeric");
        sotto.pack_start(&etichetta);
        etichetta
    });
    let termina = gtk::Button::with_mnemonic(t(T::TerminaProcesso));
    termina.add_css_class("destructive-action");
    termina.set_sensitive(false);
    sotto.pack_end(&termina);
    let pulsante = termina.clone();
    schede.connect_visible_child_name_notify(move |s| {
        pulsante.set_visible(s.visible_child_name().as_deref() == Some("processi"));
    });

    let radice = gtk::Box::new(gtk::Orientation::Vertical, 0);
    radice.append(&schede);
    radice.append(&sotto);
    finestra.set_child(Some(&radice));

    let stato = Rc::new(Stato {
        finestra: finestra.clone(),
        lettore: RefCell::new(lettore),
        griglia,
        pannello,
        barra,
        timer: RefCell::new(None),
    });

    let debole = Rc::downgrade(&stato);
    termina.connect_clicked(move |_| {
        if let Some(s) = debole.upgrade() {
            s.termina(false);
        }
    });
    let pulsante = termina.clone();
    stato
        .griglia
        .quando_cambia_la_scelta(move |c_e| pulsante.set_sensitive(c_e));

    azione(&stato, "aggiorna", |s| s.aggiorna());
    azione(&stato, "termina", |s| s.termina(false));
    azione(&stato, "forza", |s| s.termina(true));
    azione(&stato, "informazioni", |s| {
        gtk::AboutDialog::builder()
            .transient_for(&s.finestra)
            .modal(true)
            .program_name("Rusttop")
            .logo_icon_name(ID)
            .version(env!("CARGO_PKG_VERSION"))
            .comments(t(T::Descrizione))
            .license_type(gtk::License::MitX11)
            .website(env!("CARGO_PKG_REPOSITORY"))
            .build()
            .present();
    });
    interruttore(&stato, "per-cpu", true, |s, si| {
        s.pannello.un_grafico_per_cpu(si)
    });
    interruttore(&stato, "kernel", false, |s, si| {
        s.griglia.mostra_kernel(si);
        s.aggiorna();
    });

    let velocita = gio::SimpleAction::new_stateful(
        "velocita",
        Some(glib::VariantTy::STRING),
        &"1000".to_variant(),
    );
    let debole = Rc::downgrade(&stato);
    velocita.connect_activate(move |a, scelta| {
        let (Some(scelta), Some(s)) = (scelta, debole.upgrade()) else {
            return;
        };
        a.set_state(scelta);
        s.velocita(scelta.str().and_then(|v| v.parse().ok()).unwrap_or(1000));
    });
    finestra.add_action(&velocita);

    menu_del_tasto_destro(&stato);

    // Canc nella griglia = Termina processo, Maiusc+Canc = Forza chiusura.
    let tasti = gtk::EventControllerKey::new();
    let debole = Rc::downgrade(&stato);
    tasti.connect_key_pressed(move |_, tasto, _, modificatori| {
        if tasto == gdk::Key::Delete
            && let Some(s) = debole.upgrade()
        {
            s.termina(modificatori.contains(gdk::ModifierType::SHIFT_MASK));
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    stato.griglia.vista.add_controller(tasti);

    stato.aggiorna();
    stato.velocita(1000);

    // La finestra tiene in vita lo stato finché è aperta.
    let tenuto = RefCell::new(Some(stato));
    finestra.connect_close_request(move |_| {
        if let Some(s) = tenuto.take() {
            s.velocita(0);
        }
        glib::Propagation::Proceed
    });
    finestra.present();
}

fn menu_del_tasto_destro(stato: &Rc<Stato>) {
    let voci = gio::Menu::new();
    voci.append(Some(t(T::TerminaProcesso)), Some("win.termina"));
    voci.append(Some(t(T::ForzaChiusura)), Some("win.forza"));
    let popover = gtk::PopoverMenu::from_model(Some(&voci));
    popover.set_has_arrow(false);
    popover.set_halign(gtk::Align::Start);
    popover.set_parent(&stato.griglia.contenitore);

    let gesto = gtk::GestureClick::new();
    gesto.set_button(gdk::BUTTON_SECONDARY);
    // In cattura: prima selezioniamo la riga sotto il puntatore, poi il menu.
    gesto.set_propagation_phase(gtk::PropagationPhase::Capture);
    let debole = Rc::downgrade(stato);
    let menu = popover.clone();
    gesto.connect_pressed(move |_, _, x, y| {
        let Some(s) = debole.upgrade() else {
            return;
        };
        if !s.griglia.seleziona_in(x, y) {
            return;
        }
        let nel_contenitore = s.griglia.vista.compute_point(
            &s.griglia.contenitore,
            &gtk::graphene::Point::new(x as f32, y as f32),
        );
        if let Some(p) = nel_contenitore {
            menu.set_pointing_to(Some(&gdk::Rectangle::new(p.x() as i32, p.y() as i32, 1, 1)));
            menu.popup();
        }
    });
    stato.griglia.vista.add_controller(gesto);
    // Il menu va staccato quando se ne va la griglia che lo regge: più tardi,
    // alla chiusura della finestra, GTK la troverebbe ancora con un figlio.
    stato
        .griglia
        .contenitore
        .connect_destroy(move |_| popover.unparent());
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id(ID).build();
    app.connect_startup(|app| {
        let stile = gtk::CssProvider::new();
        stile.load_from_string(include_str!("stile.css"));
        if let Some(schermo) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(
                &schermo,
                &stile,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
            );
        }
        let esci = gio::SimpleAction::new("esci", None);
        let a = app.downgrade();
        esci.connect_activate(move |_, _| {
            if let Some(a) = a.upgrade() {
                a.quit();
            }
        });
        app.add_action(&esci);
        app.set_accels_for_action("app.esci", &["<Control>q"]);
        app.set_accels_for_action("win.aggiorna", &["F5"]);
    });
    app.connect_activate(costruisci);
    app.run()
}
