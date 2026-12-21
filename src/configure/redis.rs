use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct RedisConfig {
  pub username: String,
  pub password: String,
  pub port: u16,
  pub host: String,
  pub database_name: String,
}

impl RedisConfig {
  pub fn get_url(&self) -> String {
    let mut url = url::Url::parse("redis://localhost").expect("valid redis base url");
    let _ = url.set_username(&self.username);
    let _ = url.set_password((!self.password.is_empty()).then_some(self.password.as_str()));
    let _ = url.set_host(Some(&self.host));
    let _ = url.set_port(Some(self.port));
    url.set_path(&format!("/{}", self.database_name));
    url.to_string()
  }
}

#[cfg(test)]
mod tests {
  use super::RedisConfig;

  #[test]
  fn test_get_url_without_credentials() {
    let config = RedisConfig {
      username: String::new(),
      password: String::new(),
      port: 6379,
      host: "127.0.0.1".to_string(),
      database_name: String::new(),
    };
    assert_eq!(config.get_url(), "redis://127.0.0.1:6379/");
  }

  #[test]
  fn test_get_url_with_credentials() {
    let config = RedisConfig {
      username: "user".to_string(),
      password: "pass@word".to_string(),
      port: 6379,
      host: "127.0.0.1".to_string(),
      database_name: "0".to_string(),
    };
    assert_eq!(
      config.get_url(),
      "redis://user:pass%40word@127.0.0.1:6379/0"
    );
  }
}
