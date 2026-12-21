use chrono::Utc;
use sea_orm::{
  ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DatabaseConnection,
  DatabaseTransaction, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set,
  sea_query::{Expr, Order},
};
use uuid::Uuid;

use crate::{
  dto::{Direction, PageQueryParam},
  entity,
  error::{AppResult, ToAppResult, invalid_input_error},
  util,
};

#[tracing::instrument]
pub async fn save(
  tx: &DatabaseTransaction,
  username: String,
  password: String,
  email: String,
) -> AppResult<Uuid> {
  let user = crate::entity::user::ActiveModel {
    id: Set(Uuid::new_v4()),
    username: Set(username),
    password: Set(util::password::hash(password).await?),
    email: Set(email),
    role: Set(crate::entity::role::RoleUser::User),
    is_active: Set(false),
    is_2fa: Set(false),
    create_at: Set(Utc::now()),
    update_at: Set(Utc::now()),
  }
  .insert(tx)
  .await?;
  Ok(user.id)
}

#[tracing::instrument]
pub async fn active(tx: &DatabaseTransaction, user: entity::user::Model) -> AppResult<()> {
  let mut user: entity::user::ActiveModel = user.into();
  user.is_active = Set(true);
  user.update_at = Set(Utc::now());
  user.update(tx).await?;
  Ok(())
}

#[tracing::instrument]
pub async fn update_password(
  db: &DatabaseConnection,
  user_id: Uuid,
  password_hash: String,
) -> AppResult<()> {
  entity::user::Entity::update_many()
    .col_expr(entity::user::Column::Password, Expr::value(password_hash))
    .col_expr(entity::user::Column::UpdateAt, Expr::value(Utc::now()))
    .filter(entity::user::Column::Id.eq(user_id))
    .exec(db)
    .await?;
  Ok(())
}

#[tracing::instrument(skip_all)]
pub async fn find_by_id<C>(conn: &C, id: Uuid) -> AppResult<Option<entity::user::Model>>
where
  C: ConnectionTrait,
{
  let model = entity::user::Entity::find_by_id(id).one(conn).await?;
  Ok(model)
}

#[tracing::instrument(skip_all)]
pub async fn find_page(
  conn: &DatabaseConnection,
  param: PageQueryParam,
) -> AppResult<Vec<entity::user::Model>> {
  let sort_column = match param.sort_by.as_deref() {
    None | Some("create_at") => entity::user::Column::CreateAt,
    Some("update_at") => entity::user::Column::UpdateAt,
    Some("username") => entity::user::Column::Username,
    Some("email") => entity::user::Column::Email,
    Some("role") => entity::user::Column::Role,
    Some("is_active") => entity::user::Column::IsActive,
    Some("is_2fa") => entity::user::Column::Is2fa,
    Some("id") => entity::user::Column::Id,
    Some(_) => {
      return Err(invalid_input_error("sort_by", "Unsupported sort field."));
    }
  };
  let sort_order = match param.sort_direction {
    Some(Direction::DESC) => Order::Desc,
    Some(Direction::ASC) | None => Order::Asc,
  };
  let page_size = param.page_size.max(1);
  let models = entity::user::Entity::find()
    .order_by(sort_column, sort_order.clone())
    .order_by(entity::user::Column::Id, Order::Asc)
    .paginate(conn, page_size)
    .fetch_page(param.page_num)
    .await?;
  Ok(models)
}

#[tracing::instrument(skip_all)]
pub async fn find_by_email_and_status(
  conn: &DatabaseConnection,
  email: &str,
  is_active: bool,
) -> AppResult<Option<entity::user::Model>> {
  let model = entity::user::Entity::find()
    .filter(
      Condition::all()
        .add(entity::user::Column::Email.eq(email))
        .add(entity::user::Column::IsActive.eq(is_active)),
    )
    .one(conn)
    .await?;
  Ok(model)
}

#[tracing::instrument]
pub async fn exist_by_email_and_status(
  tx: &DatabaseTransaction,
  email: &str,
  is_active: bool,
) -> AppResult<bool> {
  Ok(
    crate::entity::user::Entity::find()
      .filter(
        Condition::all()
          .add(crate::entity::user::Column::IsActive.eq(is_active))
          .add(crate::entity::user::Column::Email.eq(email)),
      )
      .one(tx)
      .await?
      .is_some(),
  )
}

#[tracing::instrument]
pub async fn check_unique_by_email(tx: &DatabaseTransaction, email: &str) -> AppResult {
  crate::entity::user::Entity::find()
    .filter(crate::entity::user::Column::Email.eq(email))
    .one(tx)
    .await?
    .check_absent_details(vec![("email".to_string(), email.to_string())])
}

#[tracing::instrument]
pub async fn check_unique_by_username(tx: &DatabaseTransaction, username: &str) -> AppResult {
  crate::entity::user::Entity::find()
    .filter(crate::entity::user::Column::Username.eq(username))
    .one(tx)
    .await?
    .check_absent_details(vec![("username".to_string(), username.to_string())])
}

#[tracing::instrument]
pub async fn check_unique_by_username_except(
  tx: &DatabaseTransaction,
  username: &str,
  user_id: Uuid,
) -> AppResult {
  crate::entity::user::Entity::find()
    .filter(crate::entity::user::Column::Username.eq(username))
    .filter(crate::entity::user::Column::Id.ne(user_id))
    .one(tx)
    .await?
    .check_absent_details(vec![("username".to_string(), username.to_string())])
}

#[tracing::instrument]
pub async fn exist_by_username_and_status(
  tx: &DatabaseTransaction,
  username: &str,
  is_active: bool,
) -> AppResult<bool> {
  Ok(
    crate::entity::user::Entity::find()
      .filter(
        Condition::all()
          .add(crate::entity::user::Column::IsActive.eq(is_active))
          .add(crate::entity::user::Column::Username.eq(username)),
      )
      .one(tx)
      .await?
      .is_some(),
  )
}
