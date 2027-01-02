//! The adjustment panel, built from libadwaita's preference groups and rows.

use crate::Trial;
use adw::prelude::*;
use gtk::{gdk, glib};
use std::cell::Cell;
use std::rc::Rc;
use trial_core::controls::{Module, PRESETS, PROFILES, Slider, Values};
use trial_core::words::Word;

type Refresh = Box<dyn Fn(Values)>;

/// The panel and the function that puts values into its widgets.
pub fn build(trial: &Rc<Trial>) -> (gtk::ScrolledWindow, Refresh) {
    let language = trial.language;
    let say = |word| language.word(word);
    // Widgets also report the changes made by the program. This tells them apart from the user's.
    let quiet = Rc::new(Cell::new(false));
    let mut refreshers: Vec<Refresh> = Vec::new();
    let column = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .build();

    for module in Module::ALL {
        let reset = gtk::Button::builder()
            .label(say(Word::Reset))
            .css_classes(["flat"])
            .valign(gtk::Align::Center)
            .build();
        reset.update_property(&[gtk::accessible::Property::Label(&format!(
            "{}: {}",
            say(Word::Reset),
            say(module.title())
        ))]);
        reset.connect_clicked(glib::clone!(
            #[strong]
            trial,
            move |_| {
                let mut values = trial.values();
                values.reset(module);
                trial.set_values(values, true);
            }
        ));
        let group = adw::PreferencesGroup::builder()
            .title(say(module.title()))
            .header_suffix(&reset)
            .build();
        refreshers.push(Box::new(move |values| {
            reset.set_sensitive(!values.is_default(module))
        }));

        match module {
            Module::WhiteBalance => {
                let names: Vec<_> = PRESETS.iter().map(|(name, ..)| say(*name)).collect();
                let row = adw::ComboRow::builder()
                    .title(say(Word::Preset))
                    .model(&gtk::StringList::new(&names))
                    .build();
                choice(&row, trial, &quiet, |values, index| {
                    values.choose_preset(index)
                });
                group.add(&row);
                refreshers.push(Box::new(move |values| {
                    row.set_selected(values.preset as u32)
                }));
            }
            Module::Profile => {
                let row = adw::ComboRow::builder()
                    .title(say(Word::ColourProfile))
                    .model(&gtk::StringList::new(&PROFILES))
                    .build();
                choice(&row, trial, &quiet, |values, index| values.profile = index);
                group.add(&row);
                refreshers.push(Box::new(move |values| {
                    row.set_selected(values.profile as u32)
                }));
                let look_table = adw::SwitchRow::builder()
                    .title(say(Word::LookTable))
                    .build();
                switch(&look_table, trial, &quiet, |values, on| {
                    values.look_table = on
                });
                group.add(&look_table);
                refreshers.push(Box::new(move |values| {
                    look_table.set_active(values.look_table)
                }));
                let curve = adw::SwitchRow::builder()
                    .title(say(Word::ProfileCurve))
                    .build();
                switch(&curve, trial, &quiet, |values, on| values.curve = on);
                group.add(&curve);
                refreshers.push(Box::new(move |values| curve.set_active(values.curve)));
            }
            Module::Exposure | Module::Tone => {}
        }
        for which in module.sliders() {
            let (row, refresh) = slider(*which, trial, &quiet);
            group.add(&row);
            refreshers.push(refresh);
        }
        if !module.advanced().is_empty() {
            let more = adw::ExpanderRow::builder()
                .title(say(Word::Advanced))
                .build();
            for which in module.advanced() {
                let (row, refresh) = slider(*which, trial, &quiet);
                more.add_row(&row);
                refreshers.push(refresh);
            }
            group.add(&more);
        }
        column.append(&group);
    }

    let panel = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .width_request(trial_core::PANEL_WIDTH as i32)
        // Without this the panel would grow with the labels inside it.
        .hexpand(false)
        .child(&column)
        .build();
    let refresh = move |values| {
        quiet.set(true);
        refreshers.iter().for_each(|refresh| refresh(values));
        quiet.set(false);
    };
    (panel, Box::new(refresh))
}

fn choice(
    row: &adw::ComboRow,
    trial: &Rc<Trial>,
    quiet: &Rc<Cell<bool>>,
    store: fn(&mut Values, usize),
) {
    row.connect_selected_notify(glib::clone!(
        #[strong]
        trial,
        #[strong]
        quiet,
        move |row| {
            if quiet.get() {
                return;
            }
            let mut values = trial.values();
            store(&mut values, row.selected() as usize);
            trial.set_values(values, true);
        }
    ));
}

fn switch(
    row: &adw::SwitchRow,
    trial: &Rc<Trial>,
    quiet: &Rc<Cell<bool>>,
    store: fn(&mut Values, bool),
) {
    row.connect_active_notify(glib::clone!(
        #[strong]
        trial,
        #[strong]
        quiet,
        move |row| {
            if quiet.get() {
                return;
            }
            let mut values = trial.values();
            store(&mut values, row.is_active());
            trial.set_values(values, true);
        }
    ));
}

/// Name, number field and track (CTL-3). libadwaita has no such row, so it is put together here.
fn slider(
    which: Slider,
    trial: &Rc<Trial>,
    quiet: &Rc<Cell<bool>>,
) -> (adw::PreferencesRow, Refresh) {
    let language = trial.language;
    let spec = which.spec();
    let name = language.word(spec.label);
    let signed = spec.min < 0.0;

    let title = gtk::Label::builder()
        .label(name)
        .xalign(0.0)
        .hexpand(true)
        .wrap(true)
        .build();
    let unit = gtk::Label::builder()
        .label(spec.unit)
        .width_chars(2)
        .xalign(0.0)
        .build();
    let field = gtk::Entry::builder()
        .width_chars(7)
        .max_width_chars(7)
        .xalign(1.0)
        .css_classes(["numeric"])
        .build();
    field.update_property(&[gtk::accessible::Property::Label(name)]);
    let track = gtk::Scale::with_range(gtk::Orientation::Horizontal, spec.min, spec.max, spec.step);
    track.set_draw_value(false);
    track.set_has_origin(false);
    track.set_increments(spec.step, spec.step * 10.0);
    track.add_mark(spec.default, gtk::PositionType::Bottom, None);
    track.update_property(&[gtk::accessible::Property::Label(name)]);

    // GtkScale does not say when a drag ends, so the button is watched separately to make the drag one undo step.
    let held = Rc::new(Cell::new(false));
    let watch = gtk::EventControllerLegacy::new();
    watch.set_propagation_phase(gtk::PropagationPhase::Capture);
    watch.connect_event(glib::clone!(
        #[strong]
        trial,
        #[strong]
        held,
        move |_, event| {
            match event.event_type() {
                gdk::EventType::ButtonPress => held.set(true),
                gdk::EventType::ButtonRelease => {
                    held.set(false);
                    trial.set_values(trial.values(), true);
                }
                _ => {}
            }
            glib::Propagation::Proceed
        }
    ));
    track.add_controller(watch);
    track.connect_value_changed(glib::clone!(
        #[strong]
        trial,
        #[strong]
        quiet,
        move |track| {
            if quiet.get() {
                return;
            }
            let mut values = trial.values();
            values.set(which, (track.value() / spec.step).round() * spec.step);
            trial.set_values(values, !held.get());
        }
    ));
    // The wheel belongs to the panel unless Ctrl is held (CTL-8). GtkScale would take it always.
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
    wheel.connect_scroll(|wheel, _, dy| {
        if wheel
            .current_event_state()
            .contains(gdk::ModifierType::CONTROL_MASK)
        {
            return glib::Propagation::Proceed;
        }
        let panel = wheel
            .widget()
            .and_then(|track| track.ancestor(gtk::ScrolledWindow::static_type()));
        if let Some(panel) = panel.and_downcast::<gtk::ScrolledWindow>() {
            let position = panel.vadjustment();
            let pixels = if wheel.unit() == gdk::ScrollUnit::Wheel {
                dy * position.page_size().powf(2.0 / 3.0)
            } else {
                dy
            };
            position.set_value(position.value() + pixels);
        }
        glib::Propagation::Stop
    });
    track.add_controller(wheel);

    // A double click on the name resets the one value (CTL-5).
    let twice = gtk::GestureClick::new();
    twice.connect_pressed(glib::clone!(
        #[strong]
        trial,
        move |_, presses, _, _| {
            if presses == 2 {
                let mut values = trial.values();
                values.set(which, spec.default);
                trial.set_values(values, true);
            }
        }
    ));
    title.add_controller(twice);

    let accept = glib::clone!(
        #[strong]
        trial,
        move |field: &gtk::Entry| {
            let mut values = trial.values();
            if let Some(value) = language.parse(&field.text()) {
                values.set(which, value);
            }
            trial.set_values(values, true);
        }
    );
    field.connect_activate(accept.clone());
    let leave = gtk::EventControllerFocus::new();
    leave.connect_leave(glib::clone!(
        #[weak]
        field,
        move |_| accept(&field)
    ));
    field.add_controller(leave);

    let top = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    top.append(&title);
    top.append(&field);
    top.append(&unit);
    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .css_classes(["slider-row"])
        .build();
    content.append(&top);
    content.append(&track);
    let row = adw::PreferencesRow::builder()
        .title(name)
        .activatable(false)
        .focusable(false)
        .child(&content)
        .build();

    let refresh = glib::clone!(
        #[strong]
        row,
        move |values: Values| {
            let value = values.get(which);
            track.set_value(value);
            let shown = language.number(value, spec.decimals, signed);
            track.update_property(&[gtk::accessible::Property::ValueText(&format!(
                "{shown} {}",
                spec.unit
            ))]);
            if !field.has_focus() && field.text() != shown {
                field.set_text(&shown);
            }
            let enabled = values.enabled(which);
            content.set_sensitive(enabled);
            row.set_tooltip_text((!enabled).then(|| language.word(Word::CurveReplacesTone)));
        }
    );
    (row, Box::new(refresh))
}
