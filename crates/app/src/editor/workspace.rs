use super::Editor;
use crate::color;
use crate::layout::Layout;
use crate::settings::Settings;
use crate::theme::{self, Hint};

pub(super) struct Workspace {
    alternate: Layout,
    alternate_rulers: bool,
    compact: bool,
    pub(super) options: bool,
    pub(super) status: bool,
}

impl Editor {
    pub(crate) fn start_workspace(&mut self) {
        let mut compact = self.settings.layout.clone();
        compact.strip = false;
        compact.dock = false;
        compact.timeline = self.scene.bundle.doc.timeline.frames > 1;
        compact.numbers = false;
        compact.hidden = false;
        compact.panes.iter_mut().for_each(|pane| pane.open = false);
        self.workspace = Some(Workspace {
            alternate: std::mem::replace(&mut self.settings.layout, compact),
            alternate_rulers: std::mem::take(&mut self.settings.rulers),
            compact: true,
            options: false,
            status: false,
        });
    }

    pub(crate) fn full_workspace(&self) -> bool {
        self.workspace.as_ref().is_none_or(|workspace| !workspace.compact)
    }

    pub(super) fn toggle_workspace(&mut self) {
        if let Some(workspace) = self.workspace.as_mut() {
            std::mem::swap(&mut self.settings.layout, &mut workspace.alternate);
            std::mem::swap(&mut self.settings.rulers, &mut workspace.alternate_rulers);
            workspace.compact = !workspace.compact;
            self.timeline_still = None;
        }
    }

    pub(crate) fn saved_settings(&self) -> Settings {
        let mut settings = self.settings.clone();
        if let Some(workspace) = self.workspace.as_ref().filter(|workspace| workspace.compact) {
            settings.layout = workspace.alternate.clone();
            settings.rulers = workspace.alternate_rulers;
        }
        settings
    }

    pub(super) fn receive_settings(&mut self, mut settings: Settings) {
        if let Some(workspace) = self.workspace.as_mut().filter(|workspace| workspace.compact) {
            workspace.alternate = std::mem::replace(&mut settings.layout, self.settings.layout.clone());
            workspace.alternate_rulers = std::mem::replace(&mut settings.rulers, self.settings.rulers);
        }
        self.settings = settings;
        self.settings_dirty = true;
    }

    pub(super) fn compact_options(&mut self, ui: &mut egui::Ui) {
        let doc = &self.scene.bundle.doc;
        let fallback = doc.palette.is_empty() && !doc.pixel_art();
        let swatches = doc.palette.iter().enumerate().map(|(i, swatch)| {
            let name = if swatch.name.is_empty() {
                &swatch.color
            } else {
                &swatch.name
            };
            (Some(i), name.as_str(), swatch.color.as_str())
        });
        let primaries = fallback
            .then_some(crate::draft::PRIMARIES)
            .into_iter()
            .flatten()
            .map(|(name, hex)| (None, name, hex));
        let current = color::hex(self.color);
        let mut picked = None;
        ui.horizontal(|ui| {
            egui::ScrollArea::horizontal()
                .id_salt("compact swatches")
                .max_width((ui.available_width() - 190.0).max(28.0))
                .auto_shrink([true, true])
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for (index, name, hex) in swatches.chain(primaries) {
                            let Some(rgba) = color::rgba_of(hex) else { continue };
                            let response = color::swatch(ui, rgba, hex.eq_ignore_ascii_case(&current), 26.0).hint(name);
                            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
                            if response.has_focus() {
                                ui.painter().rect_stroke(
                                    response.rect.expand(1.0),
                                    theme::radius::CONTROL,
                                    egui::Stroke::new(1.0, theme::ACCENT),
                                    egui::StrokeKind::Outside,
                                );
                            }
                            if response.clicked() {
                                picked = Some((index, rgba));
                            }
                        }
                    });
                });
            crate::widgets::labelled_slider(
                ui,
                "brush size",
                egui::Slider::new(&mut self.size, 0.5..=800.0).logarithmic(true),
            )
            .hint("brush size in canvas px ([ and ], or hold cmd alt and drag sideways on the canvas)");
        });
        if let Some((index, rgba)) = picked {
            self.swatch_picked = index;
            self.pick_new_colour(rgba);
        }
    }
}
