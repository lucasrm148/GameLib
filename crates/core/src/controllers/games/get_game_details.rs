use crate::error::{CoreError, CoreResult};
use crate::models::access::AccessScope;
use crate::models::game_details::GameDetails;
use crate::ports::game_repository::GameRepository;

pub async fn get_game_details(
    repo: &dyn GameRepository,
    game_id: &str,
    scope: AccessScope,
) -> CoreResult<GameDetails> {
    repo.get_game_details(game_id, scope)
        .await?
        .ok_or_else(|| CoreError::NotFound(game_id.to_string()))
}
