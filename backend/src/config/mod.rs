pub mod path;
pub mod settings;

pub use path::PathConfig;
pub use settings::{ListenTarget, Settings};

#[derive(Debug, Clone)]
pub struct Config {
    pub path: PathConfig,
    pub settings: Settings,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let _ = dotenvy::dotenv();

        let path = PathConfig::load()?;
        let settings = Settings::load()?;

        Ok(Self { path, settings })
    }
}
