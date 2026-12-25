use std::{fs, path::PathBuf};

use crate::error::BmtwError;

const SYS_FS_BASE: &str = "/sys/class/power_supply";

pub type SysFsPath = PathBuf;

pub struct Battery(PathBuf);

impl Battery {
    pub fn new(bat_name: String) -> Result<Self, BmtwError> {
        let path = PathBuf::from(SYS_FS_BASE).join(&bat_name);

        if !path.exists() {
            return Err(BmtwError::InvalidBattery(bat_name));
        }

        Ok(Self(path))
    }

    pub fn charge_control_end_threshold(&self, max: u8) -> Result<(), BmtwError> {
        if !(1_u8..=100_u8).contains(&max) {
            return Err(BmtwError::InvalidMaxCharge(max));
        }

        let path = self.0.join("charge_control_end_threshold");

        if !path.exists() {
            return Err(BmtwError::InvalidAction(path));
        }

        fs::write(&path, format!("{max}\n"))?;

        Ok(())
    }
}
