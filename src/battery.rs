use std::{
    fs,
    io::{self, Read},
    path::PathBuf,
};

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

    pub fn get_charge_control_end_threshold(&self) -> Result<u8, BmtwError> {
        let path = self.threshold_path()?;
        let mut buf = [0_u8; 8];
        let mut file = fs::File::open(&path).inspect_err(|err| {
            error!(path = %path.display(), error = %err, "failed to open charge threshold");
        })?;
        let bytes_read = file.read(&mut buf).inspect_err(|err| {
            error!(path = %path.display(), error = %err, "failed to read charge threshold");
        })?;

        let raw = std::str::from_utf8(&buf[..bytes_read])
            .inspect_err(|err| {
                error!(path = %path.display(), error = %err, "invalid utf8 in charge threshold");
            })?
            .trim();

        Ok(raw.parse::<u8>().inspect_err(|err| {
            error!(path = %path.display(), value = raw, error = %err, "failed to parse charge threshold");
        })?)
    }

    pub fn charge_control_end_threshold(&self, max: u8) -> Result<(), BmtwError> {
        if !(1_u8..=100_u8).contains(&max) {
            error!(max_charge = max, path = %self.0.display(), "max_charge is out of range");
            return Err(BmtwError::InvalidMaxCharge(max));
        }

        let path = self.threshold_path()?;

        fs::write(&path, format!("{max}\n")).inspect_err(|err| {
            error!(path = %path.display(), max_charge = max, error = %err, "failed to write charge threshold");
        })?;

        Ok(())
    }

    fn threshold_path(&self) -> Result<PathBuf, BmtwError> {
        let path = self.0.join("charge_control_end_threshold");

        if !path.exists() {
            error!(path = %path.display(), "charge_control_end_threshold file does not exist");
            return Err(BmtwError::InvalidAction(path));
        }

        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_charge_control_end_threshold() -> Result<(), BmtwError> {
        let dir = std::env::temp_dir().join(format!("bmtw_test_{}", std::process::id()));
        fs::create_dir_all(&dir)?;
        fs::write(dir.join("charge_control_end_threshold"), b"80\n")?;

        let bat = Battery(dir.clone());
        let threshold = bat.get_charge_control_end_threshold()?;
        fs::remove_dir_all(&dir)?;

        assert_eq!(threshold, 80);
        Ok(())
    }
}
