use tracing::error;

use crate::error::{AppError, AppResult};

/// If a task is fail fast after encounter an error node goes down.
pub type IsFailFast = bool;
pub type Task = (IsFailFast, futures::future::BoxFuture<'static, AppResult>);

pub async fn join_all(tasks: Vec<Task>) -> AppResult {
  let (sender, mut receiver) = tokio::sync::mpsc::channel::<AppError>(1);
  let mut handles = Vec::with_capacity(tasks.len());
  for (is_fail_fast, task) in tasks {
    let sender = is_fail_fast.then(|| sender.clone());
    handles.push(tokio::spawn(async move {
      if let Err(err) = task.await {
        if let Some(sender) = sender {
          if let Err(send_err) = sender.send(err).await {
            error!("Could not report the task failure: {send_err}.");
          }
        } else {
          error!("A non-fatal task failed: {err}.");
        }
      }
    }));
  }
  drop(sender);
  let result = match receiver.recv().await {
    Some(err) => Err(err),
    None => Ok(()),
  };
  if result.is_err() {
    for handle in handles {
      handle.abort();
    }
  }
  result
}

#[cfg(test)]
mod tests {
  use futures::FutureExt;

  use super::*;

  #[tokio::test]
  async fn test_join_all_returns_ok_when_all_tasks_succeed() {
    let tasks: Vec<Task> = vec![
      (true, async { Ok(()) }.boxed()),
      (false, async { Ok(()) }.boxed()),
    ];
    join_all(tasks).await.unwrap();
  }

  #[tokio::test]
  async fn test_join_all_returns_first_fail_fast_error() {
    let tasks: Vec<Task> = vec![
      (
        true,
        async { Err(AppError::BadRequestError("task failed".to_string())) }.boxed(),
      ),
      (true, async { Ok(()) }.boxed()),
    ];
    let err = join_all(tasks).await.unwrap_err();
    assert!(matches!(err, AppError::BadRequestError(_)));
  }
}
