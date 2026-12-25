use std::{collections::HashMap, fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::error::BmtwError;

const DEFAULT_CONFIG: &str = r#"[BAT0]
max_charge = 80
"#;

#[derive(Serialize, Deserialize, Debug)]
pub struct Config {
    #[serde(flatten)]
    pub batteries: HashMap<String, Battery>,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Battery {
    pub max_charge: u8,
}

pub fn load_start_config() -> Result<Config, BmtwError> {
    let config_path = paths::start_path()?;
    let content = match fs::read_to_string(&config_path) {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            write_default_config(&config_path)?;

            DEFAULT_CONFIG.to_string()
        }
        Err(source) => {
            return Err(BmtwError::IoError(source));
        }
    };

    let config: Config = toml::de::from_str(&content)?;

    Ok(config)
}

fn write_default_config(path: &Path) -> Result<(), BmtwError> {
    if let Some(parent) = path.parent()
        && !path.exists()
    {
        fs::create_dir_all(parent)?;
    }

    fs::write(path, DEFAULT_CONFIG).map_err(|source| BmtwError::IoError(source))
}

mod paths {
    use std::path::PathBuf;

    use crate::error::BmtwError;

    pub fn config_path() -> Result<PathBuf, BmtwError> {
        let home = std::env::var_os("HOME").ok_or(BmtwError::MissingHome)?;

        Ok(PathBuf::from(home).join(".config/bmtw"))
    }

    pub fn start_path() -> Result<PathBuf, BmtwError> {
        Ok(config_path()?.join("start.toml"))
    }
}
