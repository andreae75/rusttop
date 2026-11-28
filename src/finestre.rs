//! La barra del titolo blu e le finestrelle di dialogo in stile NT.

use gtk::prelude::*;

use crate::lingua::{T, t};

/// Barra del titolo con icona, nome e pulsanti. `completa` aggiunge riduci e ingrandisci.
pub fn barra_del_titolo(finestra: &impl IsA<gtk::Window>, titolo: &str, completa: bool) {
    let finestra = finestra.upcast_ref::<gtk::Window>();
    let barra = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    barra.add_css_class("titolo");

    let icona = gtk::Image::from_icon_name(crate::ID);
    icona.set_pixel_size(16);
    barra.append(&icona);
    let testo = gtk::Label::new(Some(titolo));
    testo.set_xalign(0.0);
    testo.set_hexpand(true);
    testo.set_ellipsize(gtk::pango::EllipsizeMode::End);
    barra.append(&testo);

    let pulsante = |segno: &str| {
        let p = gtk::Button::with_label(segno);
        p.add_css_class("comando");
        p.set_focusable(false);
        p.set_valign(gtk::Align::Center);
        barra.append(&p);
        p
    };
    if completa {
        let riduci = pulsante("_");
        let f = finestra.downgrade();
        riduci.connect_clicked(move |_| {
            if let Some(f) = f.upgrade() {
                f.minimize();
            }
        });
        let ingrandisci = pulsante("□");
        let f = finestra.downgrade();
        ingrandisci.connect_clicked(move |_| {
            if let Some(f) = f.upgrade() {
                if f.is_maximized() {
                    f.unmaximize();
                } else {
                    f.maximize();
                }
            }
        });
    }
    let chiudi = pulsante("×");
    let f = finestra.downgrade();
    chiudi.connect_clicked(move |_| {
        if let Some(f) = f.upgrade() {
            f.close();
        }
    });

    let maniglia = gtk::WindowHandle::new();
    maniglia.set_child(Some(&barra));
    finestra.set_titlebar(Some(&maniglia));
}

/// Finestrella con un messaggio. Con `conferma` chiede Sì/No (No è la scelta
/// predefinita) e chiama la funzione solo se si risponde Sì.
pub fn messaggio(
    madre: &gtk::ApplicationWindow,
    titolo: &str,
    testo: &str,
    conferma: Option<Box<dyn Fn()>>,
) {
    let finestra = gtk::Window::builder()
        .transient_for(madre)
        .modal(true)
        .resizable(false)
        .build();
    barra_del_titolo(&finestra, titolo, false);

    let colonna = gtk::Box::new(gtk::Orientation::Vertical, 14);
    colonna.add_css_class("dialogo");
    let etichetta = gtk::Label::new(Some(testo));
    etichetta.set_wrap(true);
    etichetta.set_max_width_chars(48);
    etichetta.set_justify(gtk::Justification::Center);
    colonna.append(&etichetta);

    let pulsanti = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    pulsanti.set_halign(gtk::Align::Center);
    let pulsante = |nome: &str| {
        let p = gtk::Button::with_label(nome);
        p.add_css_class("largo");
        let f = finestra.downgrade();
        p.connect_clicked(move |_| {
            if let Some(f) = f.upgrade() {
                f.close();
            }
        });
        pulsanti.append(&p);
        p
    };
    let predefinito = match conferma {
        Some(fai) => {
            pulsante(t(T::Si)).connect_clicked(move |_| fai());
            pulsante(t(T::No))
        }
        None => pulsante(t(T::Ok)),
    };
    colonna.append(&pulsanti);
    finestra.set_child(Some(&colonna));

    let esc = gtk::EventControllerKey::new();
    let f = finestra.downgrade();
    esc.connect_key_pressed(move |_, tasto, _, _| {
        if tasto == gtk::gdk::Key::Escape
            && let Some(f) = f.upgrade()
        {
            f.close();
            return gtk::glib::Propagation::Stop;
        }
        gtk::glib::Propagation::Proceed
    });
    finestra.add_controller(esc);
    finestra.present();
    predefinito.grab_focus();
}
