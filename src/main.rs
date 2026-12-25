use std::fmt::Debug;

use crate::{battery::Battery, config::load_start_config, error::BmtwError};

mod battery;
mod config;
mod error;

fn main() -> Result<(), BmtwError> {
    let conf = load_start_config()?;

    for (bat_name, bat_conf) in conf.batteries {
        println!("Config for {bat_name}");

        let bat = Battery::new(bat_name)?;

        bat.charge_control_end_threshold(bat_conf.max_charge)?;
    }

    Ok(())
}
