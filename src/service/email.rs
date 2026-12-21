use tracing::info;

use crate::client::email::{EmailClient, EmailClientExt};
use crate::constant::{APP_EMAIL_ADDR, TEMPLATE_ENGINE};
use crate::dto::{Email, Template};
use crate::error::AppResult;

pub async fn send_email(
  client: &EmailClient,
  template: &Template,
  subject: &str,
  receiver_addr: &str,
) -> AppResult {
  info!("Send: {subject} email to addr: {receiver_addr}.");
  let email = create_email(template, subject, receiver_addr)?;
  client.send_email(&email).await?;
  info!("Sent the email successfully to: {receiver_addr}.");
  Ok(())
}

pub fn create_email(template: &Template, subject: &str, receiver_addr: &str) -> AppResult<Email> {
  info!("Create email with subject: {subject}.");
  Ok(Email::new(
    APP_EMAIL_ADDR.to_string(),
    receiver_addr.to_string(),
    subject.to_string(),
    TEMPLATE_ENGINE.render(template)?,
  ))
}
