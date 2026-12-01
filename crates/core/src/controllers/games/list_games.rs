use crate::error::CoreResult;
use crate::models::access::AccessScope;
use crate::models::filters::GameListFilter;
use crate::models::game_summary::GameSummary;
use crate::ports::game_repository::GameRepository;

pub async fn list_games(
    repo: &dyn GameRepository,
    filter: &GameListFilter,
    scope: AccessScope,
) -> CoreResult<Vec<GameSummary>> {
    repo.list_games(scope, filter).await
}
