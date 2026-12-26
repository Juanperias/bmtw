use std::{collections::HashMap, fs, path::Path};

use chrono::Weekday;
use serde::{Deserialize, Serialize};
use tracing::{debug, error, info, warn};

use crate::error::BmtwError;

const DEFAULT_CONFIG: &str = r#"[BAT0]
max_charge = 80
"#;

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    #[serde(flatten)]
    pub batteries: HashMap<String, BatteryConfig>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct BatteryConfig {
    pub max_charge: u8,
    #[serde(default)]
    pub special_days: Vec<Weekday>,
    pub special_day_max_charge: Option<u8>,
}

impl BatteryConfig {
    pub fn effective_max_charge(&self, today: Weekday) -> u8 {
        match self.special_day_max_charge {
            Some(special) if self.special_days.contains(&today) => special,
            _ => self.max_charge,
        }
    }
}

pub fn load_start_config() -> Result<Config, BmtwError> {
    let config_path = paths::start_path()?;

    let content = match fs::read_to_string(&config_path) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            warn!(path = %config_path.display(), "config file not found, creating default config");
            write_default_config(&config_path)?;

            DEFAULT_CONFIG.to_string()
        }
        Err(source) => {
            error!(path = %config_path.display(), error = %source, "failed to read config file");
            return Err(BmtwError::IoError(source));
        }
    };

    let config: Config = toml::de::from_str(&content).inspect_err(|err| {
        error!(path = %config_path.display(), error = %err, "failed to parse config file");
    })?;

    debug!(
        batteries = ?config.batteries.keys().collect::<Vec<_>>(),
        "parsed start config"
    );

    Ok(config)
}

fn write_default_config(path: &Path) -> Result<(), BmtwError> {
    if let Some(parent) = path.parent()
        && !path.exists()
    {
        debug!(dir = %parent.display(), "creating config directory");
        fs::create_dir_all(parent).inspect_err(|err| {
            error!(dir = %parent.display(), error = %err, "failed to create config directory");
        })?;
    }

    fs::write(path, DEFAULT_CONFIG)
        .inspect(|()| info!(path = %path.display(), "wrote default config"))
        .map_err(|source| {
            error!(path = %path.display(), error = %source, "failed to write default config");
            BmtwError::IoError(source)
        })
}

mod paths {
    use std::path::PathBuf;

    use tracing::{error, trace};

    use crate::error::BmtwError;

    pub fn config_path() -> Result<PathBuf, BmtwError> {
        let home = std::env::var_os("HOME")
            .ok_or(BmtwError::MissingHome)
            .inspect_err(|err| {
                error!(error = %err, "HOME environment variable is not set");
            })?;

        let path = PathBuf::from(home).join(".config/bmtw");

        Ok(path)
    }

    pub fn start_path() -> Result<PathBuf, BmtwError> {
        let path = config_path()?.join("start.toml");

        Ok(path)
    }
}
