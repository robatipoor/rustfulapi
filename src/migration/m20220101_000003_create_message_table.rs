use sea_orm_migration::{prelude::*, sea_orm::TransactionTrait};

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
  async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    let db = manager.get_connection();
    let tx = db.begin().await?;
    tx.execute_unprepared(
      r#"CREATE TYPE message_kind AS ENUM ('ActiveCode', 'LoginCode', 'ForgetPasswordCode')"#,
    )
    .await?;
    tx.execute_unprepared(
      r#"CREATE TYPE message_status AS ENUM ('Pending', 'Sending', 'Success', 'Failed')"#,
    )
    .await?;
    tx.execute_unprepared(
      r#"CREATE TABLE message (
            id UUID NOT NULL PRIMARY KEY,
            kind message_kind NOT NULL,
            content TEXT NOT NULL,
            status message_status NOT NULL,
            user_id UUID NOT NULL,
            create_at TIMESTAMPTZ DEFAULT current_timestamp,
            update_at TIMESTAMPTZ DEFAULT current_timestamp,
            CONSTRAINT fk_message_user FOREIGN KEY(user_id) REFERENCES users(id)
        )"#,
    )
    .await?;

    tx.commit().await?;
    Ok(())
  }

  async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
    let conn = manager.get_connection();
    let tx = conn.begin().await?;
    tx.execute_unprepared("ALTER TABLE message DROP CONSTRAINT fk_message_user")
      .await?;
    tx.execute_unprepared("DROP TABLE IF EXISTS message")
      .await?;
    tx.execute_unprepared("DROP TYPE IF EXISTS message_kind")
      .await?;
    tx.execute_unprepared("DROP TYPE IF EXISTS message_status")
      .await?;
    tx.commit().await?;
    Ok(())
  }
}
