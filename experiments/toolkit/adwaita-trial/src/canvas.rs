//! The photograph's area: a widget that draws the grey surround, the border and the picture itself.

use crate::Trial;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene, gsk};
use std::cell::OnceCell;
use std::rc::Rc;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Canvas {
        pub trial: OnceCell<Rc<Trial>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Canvas {
        const NAME: &'static str = "TankTrialCanvas";
        type Type = super::Canvas;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_accessible_role(gtk::AccessibleRole::Img);
        }
    }

    impl ObjectImpl for Canvas {}

    impl WidgetImpl for Canvas {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let (width, height) = (widget.width() as f32, widget.height() as f32);
            let [r, g, b] = trial_core::SURROUND.map(|v| f32::from(v) / 255.0);
            snapshot.append_color(
                &gdk::RGBA::new(r, g, b, 1.0),
                &graphene::Rect::new(0.0, 0.0, width, height),
            );
            let Some(trial) = self.trial.get() else {
                return;
            };
            let Some(native) = widget.native() else {
                return;
            };
            let Some(surface) = native.surface() else {
                return;
            };

            let scale = surface.scale();
            let margin = f64::from(trial_core::MARGIN) * 2.0;
            let room = (
                (f64::from(width) - margin) * scale,
                (f64::from(height) - margin) * scale,
            );
            let texture = trial.texture(room, scale);
            let (w, h) = (
                f64::from(texture.width()) / scale,
                f64::from(texture.height()) / scale,
            );

            // The corner must fall on a screen pixel, or the compositor would show the picture interpolated.
            let (inset_x, inset_y) = native.surface_transform();
            let origin = widget
                .compute_point(&native, &graphene::Point::zero())
                .unwrap_or_else(graphene::Point::zero);
            let snap = |room: f64, size: f64, offset: f64| {
                (((room - size) / 2.0 + offset) * scale).round() / scale - offset
            };
            let x = snap(f64::from(width), w, f64::from(origin.x()) + inset_x) as f32;
            let y = snap(f64::from(height), h, f64::from(origin.y()) + inset_y) as f32;
            let place = graphene::Rect::new(x, y, w as f32, h as f32);

            if trial.border() {
                snapshot.append_color(
                    &gdk::RGBA::WHITE,
                    &place.inset_r(-trial_core::BORDER, -trial_core::BORDER),
                );
            }
            snapshot.append_scaled_texture(&texture, gsk::ScalingFilter::Nearest, &place);
        }
    }
}

glib::wrapper! {
    pub struct Canvas(ObjectSubclass<imp::Canvas>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Canvas {
    pub fn new(name: &str) -> Canvas {
        let canvas: Canvas = glib::Object::builder()
            .property("hexpand", true)
            .property("vexpand", true)
            .build();
        canvas.set_overflow(gtk::Overflow::Hidden);
        canvas.update_property(&[gtk::accessible::Property::Label(name)]);
        canvas
    }

    /// Connects the state. The widget draws only its surround until then.
    pub fn attach(&self, trial: &Rc<Trial>) {
        if self.imp().trial.set(trial.clone()).is_err() {
            return;
        }
        let drag = gtk::GestureDrag::new();
        let last = Rc::new(std::cell::Cell::new((0.0, 0.0)));
        drag.connect_drag_begin(glib::clone!(
            #[strong]
            last,
            move |_, _, _| last.set((0.0, 0.0))
        ));
        drag.connect_drag_update(glib::clone!(
            #[strong]
            trial,
            move |_, x, y| {
                let (before_x, before_y) = last.replace((x, y));
                trial.pan(x - before_x, y - before_y);
            }
        ));
        self.add_controller(drag);
    }
}
