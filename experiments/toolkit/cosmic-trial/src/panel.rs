//! The adjustment panel, built from libcosmic's settings sections.

use crate::{Message, Trial, style};
use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget;
use cosmic::widget::settings::{self, section};
use trial_core::controls::{Module, PRESETS, PROFILES, Slider};
use trial_core::words::Word;

pub fn view(trial: &Trial) -> Element<'_, Message> {
    let say = |word| trial.language.word(word);
    let mut column = widget::column::with_capacity(Module::ALL.len())
        .spacing(18)
        .padding(12);
    for module in Module::ALL {
        let changed = !trial.values.is_default(module);
        let reset = widget::button::text(say(Word::Reset))
            .on_press_maybe(changed.then_some(Message::ResetModule(module)));
        let header = widget::row::with_capacity(2)
            .push(widget::text::heading(say(module.title())).width(Length::Fill))
            .push(reset)
            .align_y(Alignment::Center);
        let mut part =
            section::with_column(widget::list_column().style(style::list())).header(header);
        match module {
            Module::WhiteBalance => {
                let names: Vec<_> = PRESETS.iter().map(|(name, ..)| say(*name)).collect();
                part = part.add(settings::item(
                    say(Word::Preset),
                    widget::dropdown(names, Some(trial.values.preset), Message::Preset),
                ));
            }
            Module::Profile => {
                let list =
                    widget::dropdown(&PROFILES[..], Some(trial.values.profile), Message::Profile);
                part = part
                    .add(settings::item(say(Word::ColourProfile), list))
                    .add(settings::item(
                        say(Word::LookTable),
                        widget::toggler(trial.values.look_table).on_toggle(Message::LookTable),
                    ))
                    .add(settings::item(
                        say(Word::ProfileCurve),
                        widget::toggler(trial.values.curve).on_toggle(Message::Curve),
                    ));
            }
            Module::Exposure | Module::Tone => {}
        }
        for which in module.sliders() {
            part = part.add(slider(trial, *which));
        }
        if !module.advanced().is_empty() {
            let icon = if trial.advanced {
                "go-up-symbolic"
            } else {
                "go-down-symbolic"
            };
            let more = widget::button::text(say(Word::Advanced))
                .trailing_icon(widget::icon::from_name(icon))
                .width(Length::Fill)
                .on_press(Message::ToggleAdvanced);
            part = part.add(more);
        }
        if trial.advanced {
            for which in module.advanced() {
                part = part.add(slider(trial, *which));
            }
        }
        column = column.push(part);
    }
    widget::container(widget::scrollable(column).height(Length::Fill))
        .width(Length::Fixed(trial_core::PANEL_WIDTH))
        .class(style::flat(trial_core::PANEL))
        .into()
}

/// Name, number field and track (CTL-3). libcosmic has no such row, so it is put together here.
fn slider(trial: &Trial, which: Slider) -> Element<'_, Message> {
    let spec = which.spec();
    let value = trial.values.get(which);
    let name = trial.language.word(spec.label);
    let enabled = trial.values.enabled(which);
    let shown = match &trial.typing {
        Some((typing, text)) if *typing == which => text.clone(),
        _ => trial.language.number(value, spec.decimals, spec.min < 0.0),
    };
    // A double click on the name resets the one value (CTL-5).
    let title = widget::mouse_area(widget::text(name).width(Length::Fill))
        .on_double_click(Message::ResetValue(which));
    let mut field = widget::text_input("", shown)
        .width(Length::Fixed(84.0))
        .padding([2, 8]);
    if enabled {
        field = field
            .on_input(move |text| Message::Typing(which, text))
            .on_submit(|_| Message::Accept)
            .on_unfocus(Message::Accept);
    }
    let top = widget::row::with_capacity(3)
        .push(title)
        .push(field)
        .push(widget::text(spec.unit).width(Length::Fixed(20.0)))
        .spacing(6)
        .align_y(Alignment::Center);
    // The slider has no disabled state: it keeps its look and the movement is dropped.
    let moved = move |value: f64| {
        if enabled {
            Message::Move(which, value)
        } else {
            Message::Ignore
        }
    };
    let track = widget::slider(spec.min..=spec.max, value, moved)
        .step(spec.step)
        .shift_step(spec.step / 10.0)
        .default(spec.default)
        .on_release(Message::Commit)
        .name(name);
    let row = widget::column::with_capacity(2)
        .push(top)
        .push(track)
        .spacing(4)
        .width(Length::Fill);
    if enabled {
        return row.into();
    }
    widget::tooltip(
        row,
        widget::text(trial.language.word(Word::CurveReplacesTone)),
        widget::tooltip::Position::Left,
    )
    .into()
}
