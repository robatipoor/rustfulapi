use chrono::Utc;
use sea_orm::{ActiveModelTrait, DatabaseTransaction, Set, TransactionTrait};
use tracing::info;
use uuid::Uuid;

use crate::constant::CHECK_EMAIL_MESSAGE;
use crate::constant::CODE_LEN;
use crate::constant::EXPIRE_FORGET_PASS_CODE_SECS;
use crate::constant::EXPIRE_INVITATION_CODE_SECS;
use crate::constant::EXPIRE_TWO_FACTOR_CODE_SECS;
use crate::dto::*;
use crate::entity;
use crate::entity::message::MessageKind;
use crate::error::AppResult;
use crate::error::ToAppResult;
use crate::error::invalid_input_error;
use crate::repo;
use crate::server::state::AppState;
use crate::service;
use crate::service::redis::ForgetPasswordKey;
use crate::service::redis::LoginKey;
use crate::service::redis::SessionKey;
use crate::util;

pub async fn register(state: AppState, req: RegisterRequest) -> AppResult<Uuid> {
  info!(
    "Register a new user with username: {}, email: {}.",
    req.username, req.email
  );
  let tx = state.db.begin().await?;
  check_unique_username_or_email(&tx, &req.username, &req.email).await?;
  let user_id = crate::repo::user::save(&tx, req.username, req.password, req.email).await?;
  let code = generate_active_code();
  repo::message::save(&tx, user_id, code, MessageKind::ActiveCode).await?;
  tx.commit().await?;
  state.messenger_notify.notify_one();
  Ok(user_id)
}

pub fn generate_active_code() -> String {
  util::random::generate_random_string(CODE_LEN)
}

pub async fn active(state: &AppState, req: ActiveRequest) -> AppResult {
  let tx = state.db.begin().await?;
  let user = crate::repo::user::find_by_id(&tx, req.user_id)
    .await?
    .to_result()?;
  if user.is_active {
    return Ok(());
  }
  let message =
    crate::repo::message::find_by_user_and_kind(&tx, req.user_id, MessageKind::ActiveCode)
      .await?
      .to_result()?;
  let expired_at =
    message.create_at + chrono::Duration::seconds(EXPIRE_INVITATION_CODE_SECS.as_secs() as i64);
  if Utc::now() > expired_at {
    return Err(invalid_input_error("code", "Code is expired."));
  }
  if message.content != req.code {
    return Err(invalid_input_error("code", "Code is invalid."));
  }
  crate::repo::user::active(&tx, user).await?;
  tx.commit().await?;
  Ok(())
}

pub async fn login(state: &AppState, req: LoginRequest) -> AppResult<LoginResponse> {
  info!("User login request for email: {}.", req.email);
  let user = crate::repo::user::find_by_email_and_status(&state.db, &req.email, true)
    .await?
    .to_result()?;
  util::password::verify(req.password, user.password.clone()).await?;
  if user.is_2fa {
    let key = LoginKey { user_id: user.id };
    let ttl = service::redis::get_ttl(&state.redis, &key).await?;
    if ttl > 0 {
      return Ok(LoginResponse::Code {
        expire_in: ttl as u64,
        message: CHECK_EMAIL_MESSAGE.to_string(),
      });
    }
    let login_code = util::random::generate_random_string(CODE_LEN);
    crate::repo::message::save(
      &*state.db,
      user.id,
      login_code.clone(),
      MessageKind::LoginCode,
    )
    .await?;
    crate::service::redis::set(&state.redis, (&key, &login_code)).await?;
    state.messenger_notify.notify_one();
    return Ok(LoginResponse::Code {
      expire_in: EXPIRE_TWO_FACTOR_CODE_SECS.as_secs(),
      message: CHECK_EMAIL_MESSAGE.to_string(),
    });
  }
  let session_id = service::session::set(&state.redis, user.id).await?;
  let resp = service::token::generate_tokens(user.id, user.role, session_id)?;
  Ok(LoginResponse::Token(resp))
}

pub async fn login2fa(state: &AppState, req: Login2faRequest) -> AppResult<TokenResponse> {
  info!(
    "User two factor login request for user_id: {}.",
    req.user_id
  );
  let user = crate::repo::user::find_by_id(&*state.db, req.user_id)
    .await?
    .to_result()?;
  if !user.is_active {
    return Err(crate::error::AppError::UserNotActiveError(
      "User account is not active.".to_string(),
    ));
  }
  if !user.is_2fa {
    return Err(invalid_input_error(
      "code",
      "Two-factor authentication is not enabled.",
    ));
  }
  let key = LoginKey {
    user_id: req.user_id,
  };
  let code = service::redis::get(&state.redis, &key).await?;
  if code.as_deref() != Some(req.code.as_str()) {
    return Err(invalid_input_error("code", "Code is invalid."));
  }
  service::redis::del(&state.redis, &key).await?;
  let session_id = service::session::set(&state.redis, user.id).await?;
  service::token::generate_tokens(user.id, user.role, session_id)
}

pub async fn logout(state: &AppState, user_id: Uuid) -> AppResult {
  info!("Logout user id: {user_id}");
  let key = SessionKey { user_id };
  service::redis::del(&state.redis, &key).await?;
  Ok(())
}

pub async fn forget_password(
  state: &AppState,
  req: ForgetPasswordQueryParam,
) -> AppResult<ForgetPasswordResponse> {
  info!("Forget password request for email: {}.", req.email);
  let user = repo::user::find_by_email_and_status(&state.db, &req.email, true)
    .await?
    .to_result()?;
  let key = ForgetPasswordKey { user_id: user.id };
  let ttl = service::redis::get_ttl(&state.redis, &key).await?;
  if ttl > 0 {
    return Ok(ForgetPasswordResponse {
      expire_in: ttl as u64,
      message: CHECK_EMAIL_MESSAGE.to_string(),
    });
  }
  let code = util::random::generate_random_string(CODE_LEN);
  repo::message::save(
    &*state.db,
    user.id,
    code.clone(),
    MessageKind::ForgetPasswordCode,
  )
  .await?;
  crate::service::redis::set(&state.redis, (&key, &code)).await?;
  state.messenger_notify.notify_one();
  Ok(ForgetPasswordResponse {
    expire_in: EXPIRE_FORGET_PASS_CODE_SECS.as_secs(),
    message: CHECK_EMAIL_MESSAGE.to_string(),
  })
}

pub async fn reset_password(state: &AppState, req: SetPasswordRequest) -> AppResult {
  info!("Reset password for user_id: {}.", req.user_id);
  let key = ForgetPasswordKey {
    user_id: req.user_id,
  };
  let code = service::redis::get(&state.redis, &key).await?;
  if code.as_deref() != Some(req.code.as_str()) {
    return Err(invalid_input_error("code", "Code is invalid."));
  }
  repo::user::find_by_id(&*state.db, req.user_id)
    .await?
    .to_result()?;
  let password = util::password::hash(req.new_password).await?;
  repo::user::update_password(&state.db, req.user_id, password).await?;
  service::redis::del(&state.redis, &key).await?;
  // Revoke existing sessions after a password reset.
  service::redis::del(
    &state.redis,
    &SessionKey {
      user_id: req.user_id,
    },
  )
  .await?;
  Ok(())
}

pub async fn get_profile(state: &AppState, user_id: Uuid) -> AppResult<ProfileResponse> {
  info!("Get user profile with id: {user_id}");
  let user = crate::repo::user::find_by_id(&*state.db, user_id)
    .await?
    .to_result()?;
  Ok(ProfileResponse::from(user))
}

pub async fn update_profile(
  state: &AppState,
  user_id: Uuid,
  req: UpdateProfileRequest,
) -> AppResult {
  info!("Update user profile with id: {user_id}");
  let tx = state.db.begin().await?;
  if let Some(username) = req.username.as_deref() {
    repo::user::check_unique_by_username_except(&tx, username, user_id).await?;
  }
  let mut user: entity::user::ActiveModel = repo::user::find_by_id(&tx, user_id)
    .await?
    .to_result()?
    .into();
  if let Some(is_2fa) = req.is_2fa {
    user.is_2fa = Set(is_2fa);
  }
  if let Some(username) = req.username {
    user.username = Set(username);
  }
  let password_changed = req.password.is_some();
  if let Some(password) = req.password {
    user.password = Set(util::password::hash(password).await?);
  }
  user.update_at = Set(Utc::now());
  user.update(&tx).await?;
  tx.commit().await?;
  if password_changed {
    // Revoke existing sessions after a password change.
    service::redis::del(&state.redis, &SessionKey { user_id }).await?;
  }
  Ok(())
}

pub async fn check_unique_username_or_email(
  tx: &DatabaseTransaction,
  username: &str,
  email: &str,
) -> AppResult {
  repo::user::check_unique_by_username(tx, username).await?;
  repo::user::check_unique_by_email(tx, email).await
}
