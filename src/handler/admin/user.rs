use axum::Json;
use axum::extract::{Query, State};
use garde::Validate;
use tracing::info;

use crate::error::{AppResponseError, AppResult};
use crate::server::state::AppState;
use crate::util::claim::UserClaims;
use crate::{dto::*, service};

/// Get list of user.
#[utoipa::path(
    get,
    path = "/api/v1/admin/user/list",
    params(PageQueryParam),
    responses(
        (status = 200, description = "Success get list of users", body = GetUserListResponse),
        (status = 400, description = "Invalid data input", body = AppResponseError),
        (status = 401, description = "Unauthorized user", body = AppResponseError),
        (status = 500, description = "Internal server error", body = AppResponseError)
    ),
    security(("jwt" = []))
)]
pub async fn list(
  State(state): State<AppState>,
  user: UserClaims,
  Query(param): Query<PageQueryParam>,
) -> AppResult<Json<GetUserListResponse>> {
  param.validate()?;
  info!("Get user list requested by user_id: {}.", user.uid);
  match service::admin::user::list(&state, &user, param).await {
    Ok(resp) => {
      info!(
        "User list fetched successfully, count: {}.",
        resp.list.len()
      );
      Ok(Json(resp))
    }
    Err(e) => {
      info!("Unsuccessful get user list: {e:?}");
      Err(e)
    }
  }
}
