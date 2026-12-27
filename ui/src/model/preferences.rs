use std::{fs, iter, path::PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::desktop;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Recents {
    pub paths: Vec<PathBuf>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pub(crate) theme: egui::ThemePreference,
    pub(crate) last_recording_directory: Option<PathBuf>,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            theme: egui::ThemePreference::Dark,
            last_recording_directory: None,
        }
    }
}

impl Preferences {
    fn recents_path() -> Option<PathBuf> {
        eframe::storage_dir(desktop::APP_ID).map(|dir| dir.join("recents.toml"))
    }

    pub fn get_recents() -> Result<Recents, String> {
        let recents_path = Self::recents_path().expect("Must exist");
        if let Ok(recents_str) = fs::read_to_string(recents_path).map_err(|e| e.to_string()) {
            toml::from_str(&recents_str).map_err(|e| e.to_string())
        } else {
            eprintln!("Errored");
            Ok(Recents::default())
        }
    }

    pub fn add_recents(path: &str) -> Result<(), String> {
        let recents_path = Self::recents_path().expect("Must exist");
        let mut recents = Self::get_recents().unwrap_or_default();
        recents.paths = iter::once(path.into())
            .chain(recents.paths)
            .take(50)
            .collect();
        let recents_str = toml::to_string_pretty(&recents).map_err(|e| e.to_string())?;
        fs::write(recents_path, recents_str).map_err(|e| e.to_string())
    }

    pub fn clear_recents() -> Result<(), String> {
        let recents_path = Self::recents_path().expect("Must exist");
        let recents = Recents::default();
        let recents_str = toml::to_string_pretty(&recents).map_err(|e| e.to_string())?;
        fs::write(recents_path, recents_str).map_err(|e| e.to_string())
    }
}
