use chrono::{Datelike, Local};
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

use crate::{battery::Battery, config::load_start_config, error::BmtwError};
use clap::{Parser, ValueEnum};

mod battery;
mod config;
mod error;

#[derive(Parser)]
pub enum Cli {
    Load,

    Set {
        key: BatteryKey,
        value: u8,
        #[arg(long, short)]
        bat: Option<String>,
    },

    Present {
        #[arg(long, short)]
        raw: bool,

        #[arg(long, short)]
        bat: String,
    },

    Get {
        key: BatteryKey,

        #[arg(long, short)]
        bat: Option<String>,
    },
}

#[derive(Clone, Debug, ValueEnum)]
pub enum BatteryKey {
    MaxCharge,
    Level,
    ModelName,
    Status,
    Tech,
    Manufacturer,
    Serial,
    CycleCount,
    Type,
    CapacityLevel,
    CurrentNow,
    VoltageNow,
}

fn main() -> Result<(), BmtwError> {
    let cli = Cli::parse();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    match cli {
        Cli::Load => load()?,
        Cli::Present { raw, bat } => {
            let battery = Battery::new(bat.clone())?;

            let present = battery.get_present()?;

            let present_text = {
                if raw {
                    present
                } else {
                    match present.as_str() {
                        "1" => format!("Battery {bat} is present"),
                        _ => format!("Battery {bat} is not present"),
                    }
                }
            };

            println!("{present_text}");
        }
        Cli::Set { key, value, bat } => {
            let battery = bat.map_or_else(Battery::default_battery, Battery::new)?;

            match key {
                BatteryKey::MaxCharge => {
                    battery.charge_control_end_threshold(value)?;
                }
                key => {
                    error!("Battery property {:?} is not writable", key);
                }
            }
        }
        Cli::Get { key, bat } => {
            let battery = bat.map_or_else(Battery::default_battery, Battery::new)?;

            match key {
                BatteryKey::MaxCharge => {
                    println!("{}%", battery.get_charge_control_end_threshold()?);
                }
                BatteryKey::Level => {
                    println!("{}%", battery.get_capacity()?);
                }
                BatteryKey::ModelName => {
                    println!("{}", battery.get_model_name()?);
                }
                BatteryKey::Status => {
                    println!("{}", battery.get_status()?);
                }
                BatteryKey::Tech => {
                    println!("{}", battery.get_technology()?);
                }
                BatteryKey::Manufacturer => {
                    println!("{}", battery.get_manufacturer()?);
                }
                BatteryKey::Serial => {
                    println!("{}", battery.get_serial_number()?);
                }
                BatteryKey::CycleCount => {
                    println!("{}", battery.get_cycle_count()?);
                }
                BatteryKey::Type => {
                    println!("{}", battery.get_type()?);
                }
                BatteryKey::CapacityLevel => {
                    println!("{}", battery.get_capacity_level()?);
                }
                BatteryKey::CurrentNow => {
                    println!("{} uA", battery.get_current_now()?);
                }
                BatteryKey::VoltageNow => {
                    println!("{} uV", battery.get_voltage_now()?);
                }
            }
        }
    }

    Ok(())
}

pub fn load() -> Result<(), BmtwError> {
    let conf = load_start_config()?;
    let today = Local::now().weekday();

    for (bat_name, bat_conf) in conf.batteries {
        let max_charge = bat_conf.effective_max_charge(today);

        info!(
            battery = %bat_name,
            max_charge,
            "applying battery configuration"
        );

        let bat = Battery::new(bat_name)?;

        bat.charge_control_end_threshold(max_charge)?;
    }

    Ok(())
}
