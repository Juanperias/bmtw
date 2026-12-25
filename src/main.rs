use std::fmt::Debug;

use tracing::{debug, error, info};
use tracing_subscriber::EnvFilter;

use crate::{battery::Battery, config::load_start_config, error::BmtwError};

mod battery;
mod config;
mod error;

fn main() -> Result<(), BmtwError> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let conf = load_start_config()?;

    for (bat_name, bat_conf) in conf.batteries {
        info!(
            battery = %bat_name,
            max_charge = bat_conf.max_charge,
            "applying battery configuration"
        );

        let bat = Battery::new(bat_name)?;

        bat.charge_control_end_threshold(bat_conf.max_charge)?;
    }

    Ok(())
}
