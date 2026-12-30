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
        sysfs_read_u8(&self.0.join("capacity"))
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

    pub fn get_type(&self) -> Result<String, BmtwError> {
        sysfs_read_string(&self.0.join("type"))
    }

    pub fn get_capacity_level(&self) -> Result<String, BmtwError> {
        sysfs_read_string(&self.0.join("capacity_level"))
    }

    pub fn get_current_now(&self) -> Result<i64, BmtwError> {
        Ok(sysfs_read_string(&self.0.join("current_now"))?.parse()?)
    }

    pub fn get_voltage_now(&self) -> Result<u64, BmtwError> {
        Ok(sysfs_read_string(&self.0.join("voltage_now"))?.parse()?)
    }

    pub fn get_charge_control_end_threshold(&self) -> Result<u8, BmtwError> {
        sysfs_read_u8(&self.0.join("charge_control_end_threshold"))
    }

    pub fn charge_control_end_threshold(&self, max: u8) -> Result<(), BmtwError> {
        if !(1_u8..=100_u8).contains(&max) {
            error!(max_charge = max, path = %self.0.display(), "max_charge is out of range");
            return Err(BmtwError::InvalidMaxCharge(max));
        }

        let path = &self.0.join("charge_control_end_threshold");

        fs::write(path, format!("{max}\n")).inspect_err(|err| {
            error!(path = %path.display(), max_charge = max, error = %err, "failed to write charge threshold");
        })?;

        Ok(())
    }
}

fn sysfs_read_string(path: &Path) -> Result<String, BmtwError> {
    if !path.exists() {
        error!(path = %path.display(), "sysfs file does not exist");
        return Err(BmtwError::InvalidAction(path.to_path_buf()));
    }

    let value = fs::read_to_string(path)?.trim().to_owned();

    if value.is_empty() {
        return Err(BmtwError::EmptyProperty);
    }

    Ok(value)
}

fn sysfs_read_u8(path: &Path) -> Result<u8, BmtwError> {
    if !path.exists() {
        error!(path = %path.display(), "sysfs file does not exist");
        return Err(BmtwError::InvalidAction(path.to_path_buf()));
    }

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
