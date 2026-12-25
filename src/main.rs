use crate::{config::load_start_config, error::BmtwError};

mod config;
mod error;

fn main() -> Result<(), BmtwError> {
    let conf = load_start_config()?;

    println!("{:?}", conf);

    Ok(())
}
