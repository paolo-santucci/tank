//! The trial window in libcosmic (iced).

mod panel;
mod photograph;
mod style;

use cosmic::app::{Core, Settings, Task};
use cosmic::iced::keyboard::{Event as KeyEvent, Key};
use cosmic::iced::widget::Shader;
use cosmic::iced::{Alignment, Event, Length, Limits, Point, Size, Subscription, event, window};
use cosmic::widget;
use cosmic::widget::segmented_button::{Entity, SingleSelectModel};
use cosmic::{Application, Element, executor};
use photograph::Photograph;
use std::cell::{Cell, RefCell};
use std::process::ExitCode;
use std::sync::Arc;
use trial_core::bench::{Bench, Step};
use trial_core::controls::{Module, Slider, Values};
use trial_core::history::History;
use trial_core::options::Options;
use trial_core::picture::{Picture, Request, View};
use trial_core::words::{Language, Word};

#[derive(Clone, Debug)]
pub enum Message {
    Workspace(Entity),
    Zoom(Entity),
    ToggleZoom,
    ToggleBorder,
    TogglePanel,
    ToggleAdvanced,
    Undo,
    Redo,
    /// A running slider movement.
    Move(Slider, f64),
    /// The end of a movement.
    Commit,
    Typing(Slider, String),
    Accept,
    Preset(usize),
    Profile(usize),
    LookTable(bool),
    Curve(bool),
    ResetValue(Slider),
    ResetModule(Module),
    PanStart,
    Pan(Point),
    PanEnd,
    Scale(f32),
    Frame,
    Ignore,
}

struct Trial {
    core: Core,
    language: Language,
    values: Values,
    history: History,
    workspaces: SingleSelectModel,
    zooms: SingleSelectModel,
    view: View,
    border: bool,
    panel: bool,
    advanced: bool,
    /// The number field being typed in, with its text so far.
    typing: Option<(Slider, String)>,
    grabbed: Option<Option<Point>>,
    scale: f32,
    // `view` only borrows the application, while the size of the picture is known only there.
    picture: RefCell<Picture>,
    shown: RefCell<Option<(Request, Values, Photograph)>>,
    bench: RefCell<Option<Bench>>,
    /// Source pixels for each preview pixel when last laid out.
    fitted: Cell<f64>,
}

/// What the application starts from.
struct Start {
    picture: Picture,
    bench: Option<Bench>,
}

impl Application for Trial {
    type Executor = executor::Default;
    type Flags = Start;
    type Message = Message;
    const APP_ID: &'static str = "io.github.paolo_santucci.TankTrial.Cosmic";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(mut core: Core, start: Start) -> (Self, Task<Message>) {
        let language = Language::from_env();
        // The picture's area reaches the edges of the window.
        core.window.content_container = false;
        let mut workspaces = SingleSelectModel::default();
        workspaces.insert().text(language.word(Word::Library));
        workspaces
            .insert()
            .text(language.word(Word::Develop))
            .activate();
        let mut zooms = SingleSelectModel::default();
        zooms.insert().text(language.word(Word::Fit)).activate();
        zooms.insert().text(language.word(Word::FullSize));
        let trial = Trial {
            core,
            language,
            values: Values::default(),
            history: History::default(),
            workspaces,
            zooms,
            view: View::Fit,
            border: false,
            panel: true,
            advanced: false,
            typing: None,
            grabbed: None,
            scale: 1.0,
            picture: RefCell::new(start.picture),
            shown: RefCell::default(),
            bench: RefCell::new(start.bench),
            fitted: Cell::new(1.0),
        };
        let Some(id) = trial.core.main_window_id() else {
            return (trial, Task::none());
        };
        let title = trial.core.set_title(Some(id), "Tank, libcosmic".into());
        let scale =
            window::scale_factor(id).map(|scale| cosmic::Action::App(Message::Scale(scale)));
        (trial, Task::batch([title, scale]))
    }

    fn subscription(&self) -> Subscription<Message> {
        let events = event::listen_with(|event, status, _| match event {
            Event::Keyboard(KeyEvent::KeyPressed { key, modifiers, .. })
                if status == event::Status::Ignored =>
            {
                let Key::Character(letter) = key else {
                    return None;
                };
                match (
                    letter.to_lowercase().as_str(),
                    modifiers.control(),
                    modifiers.shift(),
                ) {
                    ("z", true, false) => Some(Message::Undo),
                    ("z", true, true) => Some(Message::Redo),
                    ("z", false, false) => Some(Message::ToggleZoom),
                    ("b", false, false) => Some(Message::ToggleBorder),
                    ("h", false, false) => Some(Message::TogglePanel),
                    _ => None,
                }
            }
            Event::Window(window::Event::Rescaled(scale)) => Some(Message::Scale(scale)),
            _ => None,
        });
        if self.bench.borrow().is_some() {
            Subscription::batch([events, window::frames().map(|_| Message::Frame)])
        } else {
            events
        }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Workspace(entity) => self.workspaces.activate(entity),
            Message::Zoom(entity) => self.set_full(self.zooms.position(entity) == Some(1)),
            Message::ToggleZoom => self.set_full(self.view == View::Fit),
            Message::ToggleBorder => self.border = !self.border,
            Message::TogglePanel => self.panel = !self.panel,
            Message::ToggleAdvanced => self.advanced = !self.advanced,
            Message::Undo => self.values = self.history.undo(),
            Message::Redo => self.values = self.history.redo(),
            Message::Move(slider, value) => self.values.set(slider, value),
            Message::Commit => self.history.commit(self.values),
            Message::Typing(slider, text) => self.typing = Some((slider, text)),
            Message::Accept => {
                let Some((slider, text)) = self.typing.take() else {
                    return Task::none();
                };
                if let Some(value) = self.language.parse(&text) {
                    self.values.set(slider, value);
                    self.history.commit(self.values);
                }
            }
            Message::Preset(index) => self.change(|values| values.choose_preset(index)),
            Message::Profile(index) => self.change(|values| values.profile = index),
            Message::LookTable(on) => self.change(|values| values.look_table = on),
            Message::Curve(on) => self.change(|values| values.curve = on),
            Message::ResetValue(slider) => {
                self.change(|values| values.set(slider, slider.spec().default))
            }
            Message::ResetModule(module) => self.change(|values| values.reset(module)),
            Message::PanStart => self.grabbed = Some(None),
            Message::Pan(to) => self.pan(to),
            Message::PanEnd => self.grabbed = None,
            Message::Scale(scale) => self.scale = scale,
            Message::Frame => return self.bench_frame(),
            Message::Ignore => {}
        }
        Task::none()
    }

    fn header_start(&self) -> Vec<Element<'_, Message>> {
        let say = |word| self.language.word(word);
        let button = |icon: &'static str, word, message| {
            widget::tooltip(
                widget::button::icon(widget::icon::from_name(icon))
                    .on_press_maybe(message)
                    .name(say(word)),
                widget::text(say(word)),
                widget::tooltip::Position::Bottom,
            )
            .into()
        };
        vec![
            button(
                "edit-undo-symbolic",
                Word::Undo,
                self.history.can_undo().then_some(Message::Undo),
            ),
            button(
                "edit-redo-symbolic",
                Word::Redo,
                self.history.can_redo().then_some(Message::Redo),
            ),
            widget::text("P1020304.ORF")
                .class(cosmic::theme::Text::Color(cosmic::iced::Color::WHITE))
                .into(),
        ]
    }

    fn header_center(&self) -> Vec<Element<'_, Message>> {
        vec![
            widget::segmented_control::horizontal(&self.workspaces)
                .width(Length::Fixed(240.0))
                .on_activate(Message::Workspace)
                .into(),
        ]
    }

    fn view(&self) -> Element<'_, Message> {
        if self.workspaces.position(self.workspaces.active()) != Some(1) {
            return widget::container(widget::text::title3(
                self.language.word(Word::LibraryNotHere),
            ))
            .center(Length::Fill)
            .into();
        }
        let canvas = widget::responsive(|size| self.canvas(size));
        let mut across = widget::row::with_capacity(2).push(canvas);
        if self.panel {
            across = across.push(panel::view(self));
        }
        widget::column::with_capacity(2)
            .push(across.height(Length::Fill))
            .push(self.footer())
            .into()
    }
}

impl Trial {
    fn change(&mut self, edit: impl FnOnce(&mut Values)) {
        edit(&mut self.values);
        self.history.commit(self.values);
    }

    fn set_full(&mut self, full: bool) {
        self.zooms.activate_position(u16::from(full));
        if full != (self.view != View::Fit) {
            self.view = if full {
                View::Full { centre: (0.5, 0.5) }
            } else {
                View::Fit
            };
        }
    }

    fn pan(&mut self, to: Point) {
        let Some(before) = &mut self.grabbed else {
            return;
        };
        let Some(from) = before.replace(to) else {
            return;
        };
        let View::Full { centre } = &mut self.view else {
            return;
        };
        let (width, height) = self.picture.borrow().size();
        let moved = |at: f64, by: f32, size: usize| {
            (at - f64::from(by * self.scale) / size as f64).clamp(0.0, 1.0)
        };
        *centre = (
            moved(centre.0, to.x - from.x, width),
            moved(centre.1, to.y - from.y, height),
        );
    }

    fn bench_frame(&mut self) -> Task<Message> {
        let step = self.bench.borrow_mut().as_mut().map(Bench::frame);
        match step {
            Some(Step::Exposure(value)) => self.values.set(Slider::Exposure, value),
            Some(Step::Done) => {
                let size = self
                    .shown
                    .borrow()
                    .as_ref()
                    .map_or((0, 0), |(request, ..)| (request.width, request.height));
                if let Some(bench) = self.bench.borrow_mut().take() {
                    println!("{}", bench.report("libcosmic", size));
                }
                return cosmic::iced::exit();
            }
            None => {}
        }
        Task::none()
    }

    /// The picture for an area in screen pixels, computed again only when something it depends on changed.
    fn texture(&self, room: (f64, f64)) -> Photograph {
        let mut picture = self.picture.borrow_mut();
        let request = picture.request(room, self.view);
        let mut shown = self.shown.borrow_mut();
        if let Some((made_for, values, photograph)) = &*shown
            && *made_for == request
            && *values == self.values
        {
            return photograph.clone();
        }
        let rendered = picture.render(request, &self.values);
        if let Some(bench) = &mut *self.bench.borrow_mut() {
            bench.computed(rendered.cost);
        }
        if request.view == View::Fit {
            self.fitted
                .set(picture.size().0 as f64 / request.width as f64);
        }
        let photograph = Photograph {
            width: rendered.width as u32,
            height: rendered.height as u32,
            rgba: Arc::new(rendered.rgba),
            serial: shown.as_ref().map_or(0, |(.., before)| before.serial + 1),
        };
        *shown = Some((request, self.values, photograph.clone()));
        photograph
    }

    fn canvas(&self, size: Size) -> Element<'_, Message> {
        let margin = trial_core::MARGIN * 2.0;
        let room = (
            f64::from((size.width - margin) * self.scale),
            f64::from((size.height - margin) * self.scale),
        );
        let photograph = self.texture(room);
        let (width, height) = (
            photograph.width as f32 / self.scale,
            photograph.height as f32 / self.scale,
        );
        let picture = Shader::new(photograph).width(width).height(height);
        let edge = if self.border { trial_core::BORDER } else { 0.0 };
        let under = if self.border {
            [0xFF; 3]
        } else {
            trial_core::SURROUND
        };
        let framed = widget::container(picture)
            .padding(edge)
            .class(style::flat(under));
        let area = widget::container(framed)
            .center(Length::Fill)
            .class(style::flat(trial_core::SURROUND));
        widget::mouse_area(area)
            .on_press(Message::PanStart)
            .on_move(Message::Pan)
            .on_release(Message::PanEnd)
            .into()
    }

    fn footer(&self) -> Element<'_, Message> {
        let say = |word| self.language.word(word);
        let toggle = |word, on, message| {
            let button = if on {
                widget::button::suggested(say(word))
            } else {
                widget::button::standard(say(word))
            };
            button.on_press(message)
        };
        // The size of the picture's area is known only after this row was built, so "Fit" shows the last known figure.
        let zoom = if self.view == View::Fit {
            100.0 / self.fitted.get()
        } else {
            100.0
        };
        let row = widget::row::with_capacity(5)
            .push(
                widget::segmented_control::horizontal(&self.zooms)
                    .width(Length::Fixed(240.0))
                    .on_activate(Message::Zoom),
            )
            .push(widget::text(format!("{zoom:.0}%")).width(Length::Fixed(44.0)))
            .push(widget::text(say(Word::NotManaged)).width(Length::Fill))
            .push(toggle(
                Word::WhiteBorder,
                self.border,
                Message::ToggleBorder,
            ))
            .push(toggle(Word::HidePanel, self.panel, Message::TogglePanel))
            .spacing(12)
            .padding([6, 12])
            .align_y(Alignment::Center);
        widget::container(row)
            .class(style::flat(trial_core::PANEL))
            .into()
    }
}

fn main() -> ExitCode {
    let options = match Options::from_args() {
        Ok(options) => options,
        Err(message) => {
            println!("{message}");
            return ExitCode::from(2);
        }
    };
    let picture = match Picture::open(&options) {
        Ok(picture) => picture,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::FAILURE;
        }
    };
    let settings = Settings::default()
        .size(Size::new(trial_core::WINDOW.0, trial_core::WINDOW.1))
        .size_limits(
            Limits::NONE
                .min_width(trial_core::WINDOW_MIN.0)
                .min_height(trial_core::WINDOW_MIN.1),
        )
        // The COSMIC icon theme is installed only with that desktop.
        .default_icon_theme("Adwaita")
        .theme(style::theme());
    match cosmic::app::run::<Trial>(
        settings,
        Start {
            picture,
            bench: options.bench.map(Bench::new),
        },
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
