use chrono::Utc;
use gaming_core::models::access::AccessScope;
use gaming_core::models::filters::GameListFilter;
use gaming_core::models::game::Game;
use gaming_core::models::game_source::GameSource;
use gaming_core::models::installation::{Installation, InstallationStatus};
use gaming_core::models::platform::{
    LOCAL_PLATFORM_ID, LOCAL_PLATFORM_SLUG, STEAM_PLATFORM_ID, STEAM_PLATFORM_SLUG,
};
use gaming_core::models::play_session::PlaySession;
use gaming_core::ports::game_repository::GameRepository;
use gaming_infra::database::connection::Database;
use gaming_infra::repositories::sqlite_game_repository::SqliteGameRepository;
use uuid::Uuid;

fn build_fixture(title: &str, is_protected: bool) -> (Game, GameSource, Installation) {
    let now = Utc::now().to_rfc3339();
    let game_id = Uuid::now_v7().to_string();
    let source_id = Uuid::now_v7().to_string();
    let installation_id = Uuid::now_v7().to_string();

    let game = Game {
        id: game_id.clone(),
        title: title.to_string(),
        description: Some("A great game".into()),
        developer: Some("Studio".into()),
        publisher: None,
        release_date: Some("2024-01-01".into()),
        genre: Some("RPG".into()),
        cover_path: None,
        banner_path: None,
        rating: Some(9),
        is_protected,
        created_at: now.clone(),
        updated_at: now.clone(),
    };

    let source = GameSource {
        id: source_id.clone(),
        game_id,
        platform_id: LOCAL_PLATFORM_ID.to_string(),
        platform_slug: LOCAL_PLATFORM_SLUG.to_string(),
        platform_name: "Local".to_string(),
        external_id: None,
        edition: None,
        created_at: now.clone(),
    };

    let installation = Installation {
        id: installation_id,
        game_source_id: source_id,
        install_path: "/games/sample".into(),
        executable_path: "/games/sample/run".into(),
        launch_args: vec!["--windowed".into()],
        working_dir: None,
        launch_uri: None,
        disk_id: None,
        status: InstallationStatus::Installed,
        last_verified_at: Some(now.clone()),
        created_at: now.clone(),
        updated_at: now,
    };

    (game, source, installation)
}

#[tokio::test]
async fn crud_and_access_scope_filtering_work_in_sqlite() {
    let db = Database::connect_in_memory()
        .await
        .expect("in-memory db should initialize");
    let repo = SqliteGameRepository::new(db.pool().clone());

    let (public_game, public_src, public_inst) = build_fixture("Hollow Knight", false);
    let (secret_game, secret_src, secret_inst) = build_fixture("Secret Game", true);

    repo.create_local_game(&public_game, &public_src, &public_inst)
        .await
        .expect("insert public game");
    repo.create_local_game(&secret_game, &secret_src, &secret_inst)
        .await
        .expect("insert protected game");

    // PublicOnly must never return protected games
    let public_list = repo
        .list_games(AccessScope::PublicOnly, &GameListFilter::default())
        .await
        .unwrap();
    assert_eq!(public_list.len(), 1);
    assert_eq!(public_list[0].title, "Hollow Knight");

    assert!(repo
        .get_game_details(&secret_game.id, AccessScope::PublicOnly)
        .await
        .unwrap()
        .is_none());

    // IncludeProtected returns both
    let full_list = repo
        .list_games(AccessScope::IncludeProtected, &GameListFilter::default())
        .await
        .unwrap();
    assert_eq!(full_list.len(), 2);

    // Update status + record play session
    let updated_inst = repo
        .update_installation_status(
            &public_inst.id,
            InstallationStatus::MissingFiles,
            "2026-11-26T12:00:00Z",
            AccessScope::PublicOnly,
        )
        .await
        .unwrap()
        .expect("installation should update");
    assert_eq!(updated_inst.status, InstallationStatus::MissingFiles);

    repo.record_play_session(&PlaySession {
        id: Uuid::now_v7().to_string(),
        game_id: public_game.id.clone(),
        installation_id: Some(public_inst.id.clone()),
        started_at: "2026-11-26T12:05:00Z".into(),
        ended_at: None,
        duration_seconds: None,
    })
    .await
    .unwrap();

    let details = repo
        .get_game_details(&public_game.id, AccessScope::PublicOnly)
        .await
        .unwrap()
        .expect("details should exist");
    assert_eq!(details.recent_sessions.len(), 1);
    assert_eq!(
        details.installations[0].status,
        InstallationStatus::MissingFiles
    );

    // Delete cascades cleanly
    let deleted = repo
        .delete_game(&public_game.id, AccessScope::PublicOnly)
        .await
        .unwrap();
    assert!(deleted);
    assert!(repo
        .get_game_details(&public_game.id, AccessScope::PublicOnly)
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn steam_upsert_tracks_disk_id_across_remounts() {
    let db = Database::connect_in_memory().await.unwrap();
    let repo = SqliteGameRepository::new(db.pool().clone());
    let now = Utc::now().to_rfc3339();
    let disk_id = "01900000-0000-7000-8000-disk00000001";

    let game_1 = Game {
        id: Uuid::now_v7().to_string(),
        title: "Hades".into(),
        description: None,
        developer: None,
        publisher: None,
        release_date: None,
        genre: None,
        cover_path: None,
        banner_path: None,
        rating: None,
        is_protected: false,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    let src_1 = GameSource {
        id: Uuid::now_v7().to_string(),
        game_id: game_1.id.clone(),
        platform_id: STEAM_PLATFORM_ID.into(),
        platform_slug: STEAM_PLATFORM_SLUG.into(),
        platform_name: "Steam".into(),
        external_id: Some("1145360".into()),
        edition: None,
        created_at: now.clone(),
    };
    let inst_1 = Installation {
        id: Uuid::now_v7().to_string(),
        game_source_id: src_1.id.clone(),
        install_path: "/mnt/disk1/SteamLibrary/steamapps/common/Hades".into(),
        executable_path: String::new(),
        launch_args: Vec::new(),
        working_dir: None,
        launch_uri: Some("steam://rungameid/1145360".into()),
        disk_id: Some(disk_id.into()),
        status: InstallationStatus::Installed,
        last_verified_at: Some(now.clone()),
        created_at: now.clone(),
        updated_at: now.clone(),
    };

    assert!(repo
        .upsert_steam_game(&game_1, &src_1, &inst_1)
        .await
        .unwrap());

    // Simulate the same drive mounted at a new path / drive letter with same disk_id
    let mut inst_remount = inst_1.clone();
    inst_remount.id = Uuid::now_v7().to_string();
    inst_remount.install_path =
        "/run/media/user/NewMount/SteamLibrary/steamapps/common/Hades".into();
    assert!(!repo
        .upsert_steam_game(&game_1, &src_1, &inst_remount)
        .await
        .unwrap());

    let list = repo
        .list_games(AccessScope::PublicOnly, &GameListFilter::default())
        .await
        .unwrap();
    assert_eq!(list.len(), 1);

    let details = repo
        .get_game_details(&list[0].id, AccessScope::PublicOnly)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(details.installations.len(), 1);
    assert_eq!(
        details.installations[0].install_path,
        "/run/media/user/NewMount/SteamLibrary/steamapps/common/Hades"
    );
}
