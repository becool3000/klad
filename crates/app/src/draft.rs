use anyhow::Result;
use klad_core::bundle::{Blank, Bundle};
use std::path::PathBuf;
use tempfile::TempDir;

pub(crate) const PRIMARIES: [(&str, &str); 3] = [("Red", "#d63838"), ("Yellow", "#f3c522"), ("Blue", "#2958cc")];

pub(crate) struct Draft {
    folder: TempDir,
    pub(crate) revision: u64,
}

impl Draft {
    pub(crate) fn new() -> Result<Self> {
        let folder = tempfile::Builder::new().prefix("klad-draft-").tempdir()?;
        let blank = Blank {
            width: 1024,
            height: 1024,
            background: Some("#f4efe6".into()),
            ..Blank::default()
        };
        let mut bundle = Bundle::blank(folder.path().join("Untitled.klad"), &blank, "editor")?;
        bundle.doc.palette = PRIMARIES
            .into_iter()
            .map(|(name, color)| klad_core::doc::Swatch {
                color: color.into(),
                name: name.into(),
                id: String::new(),
                ramp: String::new(),
            })
            .collect();
        bundle.save()?;
        bundle.stamp("editor")?;
        Ok(Self {
            folder,
            revision: bundle.doc.rev,
        })
    }

    pub(crate) fn path(&self) -> PathBuf {
        self.folder.path().join("Untitled.klad")
    }
}
