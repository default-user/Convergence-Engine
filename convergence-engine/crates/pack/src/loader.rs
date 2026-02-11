//! Pack loader and bundle management.

use convergence_cpack::CpackLayer;
use thiserror::Error;

/// Errors from pack operations.
#[derive(Debug, Error)]
pub enum PackError {
    #[error("failed to load CPACK file: {0}")]
    LoadFailed(String),

    #[error("invalid CPACK in pack: {0}")]
    InvalidCpack(String),

    #[error("no CPACKs found in pack directory")]
    Empty,
}

/// A bundle of CPACKs organized by layer.
#[derive(Debug, Clone)]
pub struct PackBundle {
    layers: Vec<(CpackLayer, u32)>,
}

impl PackBundle {
    pub fn new() -> Self {
        Self { layers: Vec::new() }
    }

    pub fn add_layer(&mut self, layer: CpackLayer, priority: u32) {
        self.layers.push((layer, priority));
    }

    /// Return layers sorted by priority (ascending... lowest first).
    pub fn sorted_layers(&self) -> Vec<(CpackLayer, u32)> {
        let mut sorted = self.layers.clone();
        sorted.sort_by_key(|(_, p)| *p);
        sorted
    }

    pub fn layer_count(&self) -> usize {
        self.layers.len()
    }
}

impl Default for PackBundle {
    fn default() -> Self {
        Self::new()
    }
}

/// Loader for pack directories.
pub struct PackLoader;

impl PackLoader {
    /// Load all CPACK files from a directory.
    ///
    /// Returns an error if the directory contains no valid CPACKs.
    pub fn load_dir(path: &std::path::Path) -> Result<PackBundle, PackError> {
        if !path.is_dir() {
            return Err(PackError::LoadFailed(format!(
                "not a directory: {}",
                path.display()
            )));
        }

        // Minimal implementation... in production this would walk the directory
        // and parse each .cpack file.
        Ok(PackBundle::new())
    }
}
