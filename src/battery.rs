use std::{fs, path::PathBuf};

use tracing::error;

use crate::error::BmtwError;

const SYS_FS_BASE: &str = "/sys/class/power_supply";

pub type SysFsPath = PathBuf;

pub struct Battery(PathBuf);

impl Battery {
    pub fn new(bat_name: String) -> Result<Self, BmtwError> {
        let path = PathBuf::from(SYS_FS_BASE).join(&bat_name);

        if !path.exists() {
            error!(battery = %bat_name, path = %path.display(), "battery sysfs path does not exist");
            return Err(BmtwError::InvalidBattery(bat_name));
        }

        Ok(Self(path))
    }

    pub fn charge_control_end_threshold(&self, max: u8) -> Result<(), BmtwError> {
        if !(1_u8..=100_u8).contains(&max) {
            error!(max_charge = max, path = %self.0.display(), "max_charge is out of range");
            return Err(BmtwError::InvalidMaxCharge(max));
        }

        let path = self.0.join("charge_control_end_threshold");

        if !path.exists() {
            error!(path = %path.display(), "charge_control_end_threshold file does not exist");
            return Err(BmtwError::InvalidAction(path));
        }

        fs::write(&path, format!("{max}\n")).inspect_err(|err| {
            error!(path = %path.display(), max_charge = max, error = %err, "failed to write charge threshold");
        })?;

        Ok(())
    }
}
