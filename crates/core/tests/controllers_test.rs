use std::path::{Path, PathBuf};
use std::sync::Mutex;

use async_trait::async_trait;
use gaming_core::controllers::games::create_game::create_local_game;
use gaming_core::controllers::games::get_game_details::get_game_details;
use gaming_core::controllers::games::list_games::list_games;
use gaming_core::controllers::installations::verify_installation::verify_installation;
use gaming_core::controllers::launcher::launch_game::launch_game;
use gaming_core::error::{CoreError, CoreResult};
use gaming_core::models::access::AccessScope;
use gaming_core::models::filters::{CreateLocalGameInput, GameListFilter};
use gaming_core::models::game::Game;
use gaming_core::models::game_details::GameDetails;
use gaming_core::models::game_source::GameSource;
use gaming_core::models::game_summary::GameSummary;
use gaming_core::models::installation::{Installation, InstallationStatus};
use gaming_core::models::play_session::PlaySession;
use gaming_core::models::steam::{CustomLibraryPath, SteamEnrichedMetadata};
use gaming_core::ports::game_repository::GameRepository;
use gaming_core::ports::os_adapter::OsAdapter;

struct FakeOsAdapter {
    executable_valid: bool,
    launched: Mutex<Vec<(String, Vec<String>)>>,
}

impl OsAdapter for FakeOsAdapter {
    fn os_name(&self) -> &'static str {
        "linux"
    }

    fn path_exists(&self, _path: &Path) -> bool {
        self.executable_valid
    }

    fn validate_executable(&self, _executable: &Path) -> bool {
        self.executable_valid
    }

    fn launch_process(
        &self,
        executable: &Path,
        args: &[String],
        _working_dir: Option<&Path>,
    ) -> CoreResult<()> {
        self.launched
            .lock()
            .unwrap()
            .push((executable.to_string_lossy().to_string(), args.to_vec()));
        Ok(())
    }

    fn open_directory(&self, _directory: &Path) -> CoreResult<()> {
        Ok(())
    }

    fn open_uri(&self, _uri: &str) -> CoreResult<()> {
        Ok(())
    }

    fn default_steam_roots(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    fn scan_drive_steam_libraries(&self) -> Vec<PathBuf> {
        Vec::new()
    }
}

#[derive(Default)]
struct InMemoryRepo {
    games: Mutex<Vec<Game>>,
    sources: Mutex<Vec<GameSource>>,
    installations: Mutex<Vec<Installation>>,
    sessions: Mutex<Vec<PlaySession>>,
}

impl InMemoryRepo {
    fn insert_protected_game(&self, id: &str, title: &str) {
        self.games.lock().unwrap().push(Game {
            id: id.to_string(),
            title: title.to_string(),
            description: None,
            developer: None,
            publisher: None,
            release_date: None,
            genre: None,
            cover_path: None,
            banner_path: None,
            rating: None,
            is_protected: true,
            created_at: "2026-11-26T00:00:00Z".into(),
            updated_at: "2026-11-26T00:00:00Z".into(),
        });
    }
}

#[async_trait]
impl GameRepository for InMemoryRepo {
    async fn create_local_game(
        &self,
        game: &Game,
        source: &GameSource,
        installation: &Installation,
    ) -> CoreResult<()> {
        self.games.lock().unwrap().push(game.clone());
        self.sources.lock().unwrap().push(source.clone());
        self.installations
            .lock()
            .unwrap()
            .push(installation.clone());
        Ok(())
    }

    async fn upsert_steam_game(
        &self,
        game: &Game,
        source: &GameSource,
        installation: &Installation,
    ) -> CoreResult<bool> {
        self.create_local_game(game, source, installation).await?;
        Ok(true)
    }

    async fn mark_missing_steam_installations_on_disk(
        &self,
        _disk_id: &str,
        _active_app_ids: &[String],
        _updated_at: &str,
    ) -> CoreResult<usize> {
        Ok(0)
    }

    async fn enrich_game_metadata(
        &self,
        _game_id: &str,
        _metadata: &SteamEnrichedMetadata,
        _updated_at: &str,
    ) -> CoreResult<()> {
        Ok(())
    }

    async fn list_steam_games_needing_enrichment(
        &self,
        _scope: AccessScope,
    ) -> CoreResult<Vec<(String, String)>> {
        Ok(Vec::new())
    }

    async fn list_custom_library_paths(
        &self,
        _platform_slug: &str,
    ) -> CoreResult<Vec<CustomLibraryPath>> {
        Ok(Vec::new())
    }

    async fn add_custom_library_path(&self, _entry: &CustomLibraryPath) -> CoreResult<()> {
        Ok(())
    }

    async fn remove_custom_library_path(&self, _id: &str) -> CoreResult<bool> {
        Ok(false)
    }

    async fn list_games(
        &self,
        scope: AccessScope,
        _filter: &GameListFilter,
    ) -> CoreResult<Vec<GameSummary>> {
        let games = self.games.lock().unwrap();
        let result = games
            .iter()
            .filter(|g| scope == AccessScope::IncludeProtected || !g.is_protected)
            .map(|g| GameSummary {
                id: g.id.clone(),
                title: g.title.clone(),
                genre: g.genre.clone(),
                developer: g.developer.clone(),
                cover_path: g.cover_path.clone(),
                rating: g.rating,
                primary_installation_id: None,
                primary_status: InstallationStatus::Installed,
                platform_names: vec!["Local".into()],
                source_count: 1,
                last_played_at: None,
            })
            .collect();
        Ok(result)
    }

    async fn get_game_details(
        &self,
        game_id: &str,
        scope: AccessScope,
    ) -> CoreResult<Option<GameDetails>> {
        let games = self.games.lock().unwrap();
        let Some(game) = games
            .iter()
            .find(|g| {
                g.id == game_id && (scope == AccessScope::IncludeProtected || !g.is_protected)
            })
            .cloned()
        else {
            return Ok(None);
        };
        let sources: Vec<GameSource> = self
            .sources
            .lock()
            .unwrap()
            .iter()
            .filter(|s| s.game_id == game_id)
            .cloned()
            .collect();
        let source_ids: Vec<&str> = sources.iter().map(|s| s.id.as_str()).collect();
        let installations = self
            .installations
            .lock()
            .unwrap()
            .iter()
            .filter(|i| source_ids.contains(&i.game_source_id.as_str()))
            .cloned()
            .collect();
        let recent_sessions = self
            .sessions
            .lock()
            .unwrap()
            .iter()
            .filter(|s| s.game_id == game_id)
            .cloned()
            .collect();

        Ok(Some(GameDetails {
            game,
            sources,
            installations,
            recent_sessions,
        }))
    }

    async fn get_installation(
        &self,
        installation_id: &str,
        _scope: AccessScope,
    ) -> CoreResult<Option<Installation>> {
        Ok(self
            .installations
            .lock()
            .unwrap()
            .iter()
            .find(|i| i.id == installation_id)
            .cloned())
    }

    async fn update_game(
        &self,
        _game: &Game,
        _installation: Option<&Installation>,
        _scope: AccessScope,
    ) -> CoreResult<bool> {
        Ok(true)
    }

    async fn delete_game(&self, _game_id: &str, _scope: AccessScope) -> CoreResult<bool> {
        Ok(true)
    }

    async fn update_installation_status(
        &self,
        installation_id: &str,
        status: InstallationStatus,
        verified_at: &str,
        _scope: AccessScope,
    ) -> CoreResult<Option<Installation>> {
        let mut installations = self.installations.lock().unwrap();
        if let Some(inst) = installations.iter_mut().find(|i| i.id == installation_id) {
            inst.status = status;
            inst.last_verified_at = Some(verified_at.to_string());
            return Ok(Some(inst.clone()));
        }
        Ok(None)
    }

    async fn record_play_session(&self, session: &PlaySession) -> CoreResult<()> {
        self.sessions.lock().unwrap().push(session.clone());
        Ok(())
    }
}

#[tokio::test]
async fn creates_verifies_and_launches_local_game() {
    let repo = InMemoryRepo::default();
    let os = FakeOsAdapter {
        executable_valid: true,
        launched: Mutex::new(Vec::new()),
    };

    let created = create_local_game(
        &repo,
        &os,
        CreateLocalGameInput {
            title: "Celeste".into(),
            description: Some("Precision platformer".into()),
            developer: Some("Maddy Makes Games".into()),
            publisher: None,
            release_date: Some("2018-01-25".into()),
            genre: Some("Platformer".into()),
            cover_path: None,
            rating: Some(10),
            install_path: "/games/celeste".into(),
            executable_path: "/games/celeste/Celeste".into(),
            launch_args: vec!["--fullscreen".into()],
            working_dir: None,
        },
        AccessScope::PublicOnly,
    )
    .await
    .expect("create should succeed");

    assert_eq!(created.game.title, "Celeste");
    assert_eq!(created.installations.len(), 1);
    assert_eq!(
        created.installations[0].status,
        InstallationStatus::Installed
    );

    let verified = verify_installation(
        &repo,
        &os,
        &created.installations[0].id,
        AccessScope::PublicOnly,
    )
    .await
    .expect("verify should succeed");
    assert_eq!(verified.status, InstallationStatus::Installed);

    let session = launch_game(
        &repo,
        &os,
        &created.game.id,
        Some(&created.installations[0].id),
        AccessScope::PublicOnly,
    )
    .await
    .expect("launch should succeed");
    assert_eq!(session.game_id, created.game.id);
    assert_eq!(os.launched.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn public_scope_hides_protected_games() {
    let repo = InMemoryRepo::default();
    repo.insert_protected_game("secret-1", "Hidden Title");

    let public_list = list_games(&repo, &GameListFilter::default(), AccessScope::PublicOnly)
        .await
        .unwrap();
    assert!(public_list.is_empty());

    let protected_lookup = get_game_details(&repo, "secret-1", AccessScope::PublicOnly).await;
    assert!(matches!(protected_lookup, Err(CoreError::NotFound(_))));

    let unlocked_list = list_games(
        &repo,
        &GameListFilter::default(),
        AccessScope::IncludeProtected,
    )
    .await
    .unwrap();
    assert_eq!(unlocked_list.len(), 1);
}
