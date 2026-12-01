use crate::error::{CoreError, CoreResult};
use crate::models::access::AccessScope;
use crate::ports::game_repository::GameRepository;

pub async fn delete_game(
    repo: &dyn GameRepository,
    game_id: &str,
    scope: AccessScope,
) -> CoreResult<()> {
    let deleted = repo.delete_game(game_id, scope).await?;
    if !deleted {
        return Err(CoreError::NotFound(game_id.to_string()));
    }
    Ok(())
}
