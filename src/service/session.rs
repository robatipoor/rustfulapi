use crate::client::redis::RedisClient;
use crate::error::{AppError, AppResult};
use crate::util::claim::UserClaims;
use tracing::info;
use uuid::Uuid;

use crate::service::redis::SessionKey;

pub async fn check(redis: &RedisClient, claims: &UserClaims) -> AppResult<Uuid> {
  let session_key = SessionKey {
    user_id: claims.uid,
  };
  let session_id = crate::service::redis::get(redis, &session_key)
    .await?
    .ok_or_else(|| AppError::InvalidSessionError("Session is missing or expired.".to_string()))?;
  if claims.sid != session_id {
    // A stale token was replayed. Revoke the session to prevent further use.
    info!(
      "Session id mismatch; revoking session for user: {}.",
      claims.uid
    );
    crate::service::redis::del(redis, &session_key).await?;
    return Err(AppError::InvalidSessionError(
      "Session is invalid.".to_string(),
    ));
  }
  Ok(claims.uid)
}

pub async fn set(redis: &RedisClient, user_id: Uuid) -> AppResult<Uuid> {
  let (key, value) = generate(user_id);
  crate::service::redis::set(redis, (&key, &value)).await?;
  Ok(value)
}

pub fn generate(user_id: Uuid) -> (SessionKey, Uuid) {
  let session_id = Uuid::new_v4();
  let key = SessionKey { user_id };
  (key, session_id)
}
