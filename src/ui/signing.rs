use crate::{i18n::t, runtime, workflow::signing};
use adw::prelude::*;
use gtk4::{Button, DropDown, Label, StringList, StringObject};

/// Release signing panel on Connection. No private key files are selected here.
pub(super) fn group() -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(t("sign.title"))
        .description(t("sign.help"))
        .build();
    let model = StringList::new(&[]);
    let keys = DropDown::new(Some(model.clone()), None::<gtk4::Expression>);
    keys.set_hexpand(true);
    let controls = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    let refresh = Button::with_label(&t("sign.refresh"));
    controls.append(&keys);
    controls.append(&refresh);
    group.add(&controls);
    let owner = Label::builder()
        .xalign(0.0)
        .wrap(true)
        .margin_top(6)
        .build();
    group.add(&owner);
    let labels = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
    let entries = labels.clone();
    keys.connect_selected_notify(move |row| {
        let entries = entries.borrow();
        owner.set_text(
            entries
                .get(row.selected() as usize)
                .map_or("", String::as_str),
        );
    });
    let status = Label::builder()
        .wrap(true)
        .selectable(true)
        .xalign(0.0)
        .wrap_mode(gtk4::pango::WrapMode::WordChar)
        .margin_top(8)
        .build();
    let actions = gtk4::Box::new(gtk4::Orientation::Horizontal, 8);
    actions.set_margin_top(8);
    for sign in [true, false] {
        let button = Button::with_label(&t(if sign { "sign.create" } else { "sign.verify" }));
        if sign {
            button.add_css_class("suggested-action");
        }
        actions.append(&button);
        let keys = keys.clone();
        let status = status.clone();
        let panel = group.downgrade();
        button.connect_clicked(move |button| {
            let Some(parent) = button.root().and_downcast::<gtk4::Window>() else {
                return;
            };
            let Some(key) = keys.selected_item().and_downcast::<StringObject>() else {
                return;
            };
            let fingerprint = key.string().to_string();
            let status = status.clone();
            let panel = panel.clone();
            super::folder_pick::pick_existing_file(&parent, &t("sign.choose"), None, move |file| {
                let (Some(path), Some(panel)) = (file, panel.upgrade()) else {
                    return;
                };
                panel.set_sensitive(false);
                status.set_text(&t("sign.busy"));
                let label = format!("{} · {}", path.display(), fingerprint);
                runtime::spawn(
                    async move { signing::process(&path, &fingerprint, sign).await },
                    move |result| {
                        panel.set_sensitive(true);
                        match result {
                            Ok(()) => status.set_text(&format!(
                                "{} · {label}",
                                t(if sign { "sign.done" } else { "sign.valid" })
                            )),
                            Err(e) => status.set_text(&format!("{e:#}")),
                        }
                    },
                );
            });
        });
    }
    let copy = Button::with_label(&t("sign.copy"));
    let dropdown = keys.clone();
    let feedback = status.clone();
    copy.connect_clicked(move |btn| {
        if let Some(key) = dropdown.selected_item().and_downcast::<StringObject>() {
            btn.clipboard().set_text(&key.string());
            feedback.set_text(&t("sign.copied"));
        }
    });
    actions.append(&copy);
    group.add(&actions);
    group.add(&status);
    let actions = actions.downgrade();
    refresh.connect_clicked(move |btn| {
        let Some(actions) = actions.upgrade() else {
            return;
        };
        actions.set_sensitive(false);
        btn.set_sensitive(false);
        let btn = btn.clone();
        let status = status.clone();
        let model = model.clone();
        let keys = keys.clone();
        let labels = labels.clone();
        runtime::spawn(signing::identities(), move |result| {
            btn.set_sensitive(true);
            model.splice(0, model.n_items(), &[]);
            labels.borrow_mut().clear();
            match result {
                Ok(ids) if !ids.is_empty() => {
                    for id in ids {
                        let kind = t(if id.local {
                            "sign.local"
                        } else {
                            "sign.public"
                        });
                        labels.borrow_mut().push(format!("{kind} · {}", id.label));
                        model.append(&id.fingerprint);
                    }
                    keys.set_selected(0);
                    actions.set_sensitive(true);
                    status.set_text(&t("sign.hint"));
                }
                Ok(_) => status.set_text(&t("sign.empty")),
                Err(e) => status.set_text(&format!("{e:#}")),
            }
        });
    });
    refresh.emit_clicked();
    group
}
