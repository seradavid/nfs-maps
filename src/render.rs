use eframe::egui::{self, Color32, Key, Stroke};

pub fn render_map() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "NFS map",
        options,
        Box::new(|_| Ok(Box::<Content>::default())),
    )
}

struct Content {
    zoom: f32,
}

impl Default for Content {
    fn default() -> Self {
        Self { zoom: 1.0 }
    }
}

impl eframe::App for Content {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Setup the central panel
        egui::CentralPanel::default().show(ctx, |ui| {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                std::process::exit(0);
            }

            // We can't use the painter inside ctx.input(), so we return the data we need to use
            let hover_pos = ctx.input(|input| {
                let pointer = &input.pointer;

                pointer.hover_pos()
            });

            let painter = ui.painter();

            if let Some(mousepos) = hover_pos {
                painter.circle(
                    mousepos,
                    50.0,
                    Color32::TRANSPARENT,
                    Stroke {
                        width: 2.0,
                        color: Color32::LIGHT_YELLOW,
                    },
                );
            }

            if ctx.input(|i| i.key_down(Key::W)) {
                self.zoom = 2.0_f32.min(self.zoom + 0.1);
                ui.ctx().request_repaint(); // make sure we note the holding.
            } else if ctx.input(|i| i.key_down(Key::S)) {
                self.zoom = 0.5_f32.max(self.zoom - 0.1);
                ui.ctx().request_repaint(); // make sure we note the holding.
            }

            ctx.set_pixels_per_point(self.zoom);
        });
    }
}
