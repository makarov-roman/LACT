use crate::{server::gpu_controller::DynGpuController, socket::get_socket_path};
use anyhow::Context;
use nix::unistd::getuid;
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};
use tracing::error;

const FILE_NAME: &str = "lactd-defaults.json";

#[skip_serializing_none]
#[derive(Serialize, Deserialize, Debug, Default)]
pub struct GpuDefaults {
    pub power_cap: Option<f64>,
    pub target_temp: Option<u32>,
}

/// Defaults that can't be read once changed, valid until reboot
pub struct RecordedDefaults {
    entries: BTreeMap<String, GpuDefaults>,
    path: Option<PathBuf>,
}

impl RecordedDefaults {
    pub fn load(path: Option<PathBuf>) -> Self {
        let entries = path
            .as_deref()
            .filter(|path| path.exists())
            .and_then(|path| {
                read_entries(path)
                    .inspect_err(|err| error!("could not load recorded GPU defaults: {err:#}"))
                    .ok()
            })
            .unwrap_or_default();

        Self { entries, path }
    }

    /// Must be called before applying settings
    pub fn sync(&mut self, controllers: &mut BTreeMap<String, DynGpuController>) {
        let previous_len = self.entries.len();

        for (id, controller) in controllers {
            if let Some(defaults) = self.entries.get(id) {
                controller.restore_defaults(defaults);
            } else if let Some(defaults) = controller.defaults() {
                self.entries.insert(id.clone(), defaults);
            }
        }

        if self.entries.len() != previous_len
            && let Some(path) = &self.path
            && let Err(err) = self.save(path)
        {
            error!("could not save recorded GPU defaults: {err:#}");
        }
    }

    fn save(&self, path: &Path) -> anyhow::Result<()> {
        fs::write(path, serde_json::to_string(&self.entries)?).context("Could not write file")
    }
}

fn read_entries(path: &Path) -> anyhow::Result<BTreeMap<String, GpuDefaults>> {
    serde_json::from_str(&fs::read_to_string(path).context("Could not read file")?)
        .context("Could not deserialize contents")
}

// Embedded daemon can't change settings
pub fn default_path() -> Option<PathBuf> {
    getuid()
        .is_root()
        .then(|| get_socket_path().with_file_name(FILE_NAME))
}
