use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct DatabaseConfig {
  pub username: String,
  pub password: String,
  pub port: u16,
  pub host: String,
  pub max_connections: u32,
  pub database_name: String,
}

impl DatabaseConfig {
  pub fn get_url(&self) -> String {
    Self::create_url(
      &self.username,
      &self.password,
      &self.host,
      self.port,
      &self.database_name,
    )
  }

  pub fn create_url(
    username: &str,
    password: &str,
    host: &str,
    port: u16,
    database_name: &str,
  ) -> String {
    let mut url = url::Url::parse("postgres://localhost").expect("valid postgres base url");
    let _ = url.set_username(username);
    let _ = url.set_password((!password.is_empty()).then_some(password));
    let _ = url.set_host(Some(host));
    let _ = url.set_port(Some(port));
    url.set_path(&format!("/{database_name}"));
    url.to_string()
  }
}

#[cfg(test)]
mod tests {
  use super::DatabaseConfig;

  #[test]
  fn test_create_url_encodes_credentials() {
    let url = DatabaseConfig::create_url("user@example.com", "p@ss:word", "localhost", 5432, "db");
    assert_eq!(
      url,
      "postgres://user%40example.com:p%40ss%3Aword@localhost:5432/db"
    );
  }
}
