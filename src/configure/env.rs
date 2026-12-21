use std::str::FromStr;

use super::Profile;

pub fn get_env_source(prefix: &str) -> config::Environment {
  config::Environment::with_prefix(prefix)
    .prefix_separator("__")
    .separator("__")
}

pub fn get_profile() -> Result<Profile, String> {
  let value = std::env::var("APP_PROFILE")
    .map_err(|_| "APP_PROFILE environment variable is not set".to_string())?;
  Profile::from_str(&value).map_err(|_| format!("Invalid APP_PROFILE value: {value}"))
}
