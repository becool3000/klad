use super::{Editor, Want};
use crate::messages::Tone;
use crate::theme::{self, Hint};
use anyhow::{Result, bail};
use egui::RichText;
use klad_core::drawings;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ask {
    SaveCopy,
    Rename,
}

#[derive(Clone, Debug)]
pub(super) struct Naming {
    pub ask: Ask,
    pub name: String,
}

pub(super) struct FirstSave {
    name: String,
    folder: PathBuf,
    error: Option<String>,
    focus_name: bool,
}

impl Editor {
    pub(crate) fn start_draft(&mut self, draft: crate::draft::Draft) {
        self.pick("ink");
        self.previous_brush = "ink".into();
        self.tool = super::Tool::Brush;
        self.size = 12.0;
        self.set_colour(crate::color::rgba_of(crate::draft::PRIMARIES[0].1).unwrap());
        self.draft = Some(draft);
    }

    pub(crate) fn is_draft(&self) -> bool {
        self.draft.is_some()
    }

    pub(crate) fn edited_draft(&self) -> bool {
        self.draft
            .as_ref()
            .is_some_and(|draft| self.scene.bundle.doc.rev != draft.revision || !self.pins.is_empty())
    }

    pub(crate) fn busy_draft(&self) -> bool {
        self.is_draft() && (self.busy() || !self.jobs.is_empty())
    }

    pub(crate) fn ask_first_save(&mut self) {
        self.first_save.get_or_insert_with(|| FirstSave {
            name: String::new(),
            folder: self.settings.drawings_folder(),
            error: None,
            focus_name: true,
        });
    }

    pub(crate) fn asking_first_save(&self) -> bool {
        self.first_save.is_some()
    }

    pub(crate) fn save_draft(&mut self, folder: &Path, name: &str) -> Result<PathBuf> {
        if !self.is_draft() || self.busy_draft() {
            bail!("finish the current edit or job first");
        }
        let name = name.trim();
        let path = Path::new(name);
        if !matches!(path.components().collect::<Vec<_>>().as_slice(), [Component::Normal(part)] if *part == path.as_os_str())
            || name.trim_end_matches(".klad").trim().is_empty()
        {
            bail!("give the drawing a name without a folder");
        }
        self.settled_for_files()?;
        std::fs::create_dir_all(folder)?;
        let root = self.scene.bundle.root.clone();
        let bundle = drawings::publish_draft(&root, &folder.join(name))?;
        let to = bundle.root.clone();
        self.scene.bundle = bundle;
        self.watch_drawing(&to);
        self.draft = None;
        self.settings.opened(&to);
        self.settings_dirty = true;
        if let Err(e) = drawings::keep_opened(&to) {
            crate::report::log(&format!("could not remember the drawing at first save: {e:#}"));
        }
        self.ctx
            .send_viewport_cmd(egui::ViewportCommand::Title(crate::start::title(Some(&to))));
        self.say(Tone::Done, format!("saved {}", self.stem()));
        Ok(to)
    }

    pub(super) fn first_save_window(&mut self, ctx: &egui::Context) {
        let Some(mut save) = self.first_save.take() else {
            return;
        };
        let shown = egui::Modal::new(egui::Id::unique("first save")).show(ctx, |ui| {
            ui.heading("Save As");
            let name = ui.label("Name");
            let field = ui.text_edit_singleline(&mut save.name).labelled_by(name.id);
            if std::mem::take(&mut save.focus_name) {
                field.request_focus();
            }
            ui.horizontal(|ui| {
                ui.label(crate::places::tilde(&save.folder));
                if crate::picker::NATIVE
                    && ui.button("Choose Folder…").clicked()
                    && let Some(folder) = crate::picker::choose_folder(Some(&save.folder), "Save in")
                {
                    save.folder = folder;
                }
            });
            if let Some(error) = &save.error {
                ui.label(error);
            }
            ui.horizontal(|ui| {
                let later = ui.button("Cancel").clicked();
                let now = ui
                    .add_enabled(!save.name.trim().is_empty(), egui::Button::new("Save"))
                    .clicked()
                    || (field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                (now, later)
            })
            .inner
        });
        let (now, later) = shown.inner;
        if later || shown.should_close() {
            return;
        }
        if now {
            match self.save_draft(&save.folder, &save.name) {
                Ok(_) => return,
                Err(error) => save.error = Some(format!("{error:#}")),
            }
        }
        self.first_save = Some(save);
    }

    fn stem(&self) -> String {
        self.scene
            .bundle
            .root
            .file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().to_string())
    }

    fn beside(&self, name: &str) -> PathBuf {
        let root = &self.scene.bundle.root;
        root.parent().map_or_else(|| PathBuf::from(name), |p| p.join(name))
    }

    pub(super) fn ask_name(&mut self, ask: Ask) {
        let name = match ask {
            Ask::SaveCopy => drawings::copy_name(&self.scene.bundle.root)
                .file_stem()
                .map_or_else(String::new, |s| s.to_string_lossy().to_string()),
            Ask::Rename => self.stem(),
        };
        self.naming = Some(Naming { ask, name });
    }

    fn settled_for_files(&mut self) -> Result<()> {
        if self.live.is_some() || self.drag.is_some() {
            bail!("finish the stroke or the move first");
        }
        self.follow_the_folder()
    }

    pub(super) fn save_copy(&mut self, name: &str, go_on: bool) -> Result<PathBuf> {
        self.settled_for_files()?;
        let made = drawings::copy(&self.scene.bundle.root, &self.beside(name.trim()))?;
        let shown = made
            .file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().to_string());
        match go_on {
            true => self.wants = Some(Want::Path(made.clone())),
            false => {
                self.settings.opened(&made);
                self.settings.opened(&self.scene.bundle.root.clone());
                self.settings_dirty = true;
                self.say(
                    Tone::Done,
                    format!("saved a copy, {shown}, next to this drawing; you go on here"),
                );
            }
        }
        Ok(made)
    }

    pub(super) fn rename_drawing(&mut self, name: &str) -> Result<PathBuf> {
        self.settled_for_files()?;
        let from = self.scene.bundle.root.clone();
        if name.trim() == self.stem() {
            return Ok(from);
        }
        let to = drawings::rename(&from, &self.beside(name.trim()))?;
        self.follow(to.clone());
        Ok(to)
    }

    pub(super) fn duplicate_drawing(&mut self) -> Result<PathBuf> {
        self.settled_for_files()?;
        let made = drawings::copy(&self.scene.bundle.root, &drawings::copy_name(&self.scene.bundle.root))?;
        self.settings.opened(&made);
        self.settings.opened(&self.scene.bundle.root.clone());
        self.settings_dirty = true;
        let shown = made
            .file_stem()
            .map_or_else(String::new, |s| s.to_string_lossy().to_string());
        self.say(
            Tone::Done,
            format!("made {shown} next to this drawing; it is in File > Open Recent"),
        );
        Ok(made)
    }

    pub(super) fn revert_drawing(&mut self) -> Result<()> {
        self.settled_for_files()?;
        match drawings::revert(&mut self.scene.bundle, "editor")? {
            true => {
                self.reload()?;
                self.say(
                    Tone::Done,
                    "back to how the drawing was when you opened it (cmd Z takes it back)",
                );
            }
            false => self.say(Tone::Info, "nothing changed since you opened the drawing"),
        }
        Ok(())
    }

    pub(super) fn naming_window(&mut self, ctx: &egui::Context) {
        let Some(mut naming) = self.naming.clone() else {
            return;
        };
        let mut open = true;
        let mut act: Option<bool> = None;
        let title = match naming.ask {
            Ask::SaveCopy => "Save a copy",
            Ask::Rename => "Rename the drawing",
        };
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, 80.0))
            .show(ctx, |ui| {
                let label = ui.label(RichText::new("name").color(theme::WEAK));
                let field = ui
                    .add(egui::TextEdit::singleline(&mut naming.name).desired_width(280.0))
                    .labelled_by(label.id);
                if field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    act = Some(naming.ask == Ask::SaveCopy);
                }
                ui.label(
                    RichText::new(match naming.ask {
                        Ask::SaveCopy => {
                            "the copy goes next to this drawing, with everything in it but its undo history"
                        }
                        Ask::Rename => "the drawing's folder takes the new name; klad goes on in it",
                    })
                    .color(theme::WEAK),
                );
                ui.horizontal(|ui| match naming.ask {
                    Ask::SaveCopy => {
                        if ui
                            .button("Save and go on in the copy")
                            .hint("open the copy instead of this drawing")
                            .clicked()
                        {
                            act = Some(true);
                        }
                        if ui
                            .button("Save, stay here")
                            .hint("keep working in this drawing")
                            .clicked()
                        {
                            act = Some(false);
                        }
                    }
                    Ask::Rename => {
                        if ui.button("Rename").clicked() {
                            act = Some(true);
                        }
                    }
                });
            });
        let done = match act {
            Some(go_on) => {
                let name = naming.name.clone();
                let result = match naming.ask {
                    Ask::SaveCopy => self.save_copy(&name, go_on).map(|_| ()),
                    Ask::Rename => self.rename_drawing(&name).map(|_| ()),
                };
                match result {
                    Ok(()) => true,
                    Err(e) => {
                        self.error(format!("{e:#}"));
                        false
                    }
                }
            }
            None => false,
        };
        self.naming = match open && !done {
            true => Some(naming),
            false => None,
        };
    }
}
