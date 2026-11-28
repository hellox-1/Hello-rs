use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Document {
    path: Option<PathBuf>,
    text: String,
    saved_text: String,
}

impl Document {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open(path: impl Into<PathBuf>) -> io::Result<Self> {
        let path = path.into();
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(error),
        };
        Ok(Self {
            path: Some(path),
            saved_text: text.clone(),
            text,
        })
    }

    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn text_mut(&mut self) -> &mut String {
        &mut self.text
    }

    pub fn is_dirty(&self) -> bool {
        self.text != self.saved_text
    }

    pub fn save(&mut self, path: impl Into<PathBuf>) -> io::Result<()> {
        let path = path.into();
        fs::write(&path, &self.text)?;
        self.path = Some(path);
        self.saved_text.clone_from(&self.text);
        Ok(())
    }
}
