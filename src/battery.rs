use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

use tracing::error;

use crate::error::BmtwError;

const SYS_FS_BASE: &str = "/sys/class/power_supply";

pub type SysFsPath = PathBuf;

#[derive(Debug)]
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

    pub fn default_battery() -> Result<Self, BmtwError> {
        for entry in fs::read_dir(SYS_FS_BASE)? {
            let Ok(entry) = entry else { continue };
            let path = entry.path();
            let Ok(kind) = fs::read_to_string(path.join("type")) else {
                continue;
            };

            if kind.trim() == "Battery" {
                return Ok(Battery(path));
            }
        }

        Err(BmtwError::NoDefaultBatteryFound)
    }

    pub fn get_capacity(&self) -> Result<u8, BmtwError> {
        sysfs_read_u8(&self.capacity_path()?)
    }

    pub fn get_model_name(&self) -> Result<String, BmtwError> {
        sysfs_read_string(&self.0.join("model_name"))
    }

    pub fn get_status(&self) -> Result<String, BmtwError> {
        sysfs_read_string(&self.0.join("status"))
    }

    pub fn get_serial_number(&self) -> Result<String, BmtwError> {
        sysfs_read_string(&self.0.join("serial_number"))
    }

    pub fn get_technology(&self) -> Result<String, BmtwError> {
        sysfs_read_string(&self.0.join("technology"))
    }

    pub fn get_manufacturer(&self) -> Result<String, BmtwError> {
        sysfs_read_string(&self.0.join("manufacturer"))
    }

    pub fn get_present(&self) -> Result<String, BmtwError> {
        sysfs_read_string(&self.0.join("present"))
    }

    pub fn get_cycle_count(&self) -> Result<u64, BmtwError> {
        Ok(sysfs_read_string(&self.0.join("cycle_count"))?.parse()?)
    }

    pub fn get_charge_control_end_threshold(&self) -> Result<u8, BmtwError> {
        sysfs_read_u8(&self.threshold_path()?)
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

    #[inline]
    fn capacity_path(&self) -> Result<PathBuf, BmtwError> {
        let path = self.0.join("capacity");

        if !path.exists() {
            error!(path = %path.display(), "capacity file does not exist");
            return Err(BmtwError::InvalidAction(path));
        }

        Ok(path)
    }

    #[inline]
    fn threshold_path(&self) -> Result<PathBuf, BmtwError> {
        let path = self.0.join("charge_control_end_threshold");

        if !path.exists() {
            error!(path = %path.display(), "charge_control_end_threshold file does not exist");
            return Err(BmtwError::InvalidAction(path));
        }

        Ok(path)
    }
}

fn sysfs_read_string(path: &Path) -> Result<String, BmtwError> {
    let value = fs::read_to_string(path)?.trim().to_owned();

    if value.is_empty() {
        return Err(BmtwError::EmptyProperty);
    }

    Ok(value)
}

fn sysfs_read_u8(path: &Path) -> Result<u8, BmtwError> {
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
