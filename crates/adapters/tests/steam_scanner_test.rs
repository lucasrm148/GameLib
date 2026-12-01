use std::fs;

use gaming_adapters::steam::disk_metadata::DISK_METADATA_FILENAME;
use gaming_adapters::steam::scanner::LocalSteamScanner;
use gaming_adapters::steam::vdf_parser::{parse_app_manifest, parse_library_folders};
use gaming_core::ports::steam_port::SteamLibraryScanner;
use uuid::Uuid;

#[test]
fn parses_library_folders_and_acf_manifests_and_persists_disk_id() {
    let temp_root = std::env::temp_dir().join(format!("gaming_org_test_{}", Uuid::now_v7()));
    let steam_root = temp_root.join("Steam");
    let extra_lib = temp_root.join("SteamLibrary");

    fs::create_dir_all(steam_root.join("steamapps")).unwrap();
    fs::create_dir_all(extra_lib.join("steamapps")).unwrap();

    let vdf = format!(
        r#""libraryfolders"
{{
    "0"
    {{
        "path" "{}"
    }}
    "1"
    {{
        "path" "{}"
    }}
}}"#,
        steam_root.to_string_lossy().replace('\\', "\\\\"),
        extra_lib.to_string_lossy().replace('\\', "\\\\")
    );
    fs::write(steam_root.join("steamapps/libraryfolders.vdf"), &vdf).unwrap();

    let acf_game = r#""AppState"
{
    "appid"        "1145360"
    "name"         "Hades"
    "StateFlags"   "4"
    "installdir"   "Hades"
    "LastUpdated"  "1730000000"
}"#;
    let acf_redist = r#""AppState"
{
    "appid"        "228980"
    "name"         "Steamworks Common Redistributables"
    "StateFlags"   "4"
    "installdir"   "Steamworks Shared"
}"#;
    let acf_proton = r#""AppState"
{
    "appid"        "1493710"
    "name"         "Proton Experimental"
    "StateFlags"   "4"
    "installdir"   "Proton - Experimental"
}"#;

    fs::write(
        extra_lib.join("steamapps/appmanifest_1145360.acf"),
        acf_game,
    )
    .unwrap();
    fs::write(
        extra_lib.join("steamapps/appmanifest_228980.acf"),
        acf_redist,
    )
    .unwrap();
    fs::write(
        extra_lib.join("steamapps/appmanifest_1493710.acf"),
        acf_proton,
    )
    .unwrap();

    let parsed_libs = parse_library_folders(&vdf);
    assert_eq!(parsed_libs.len(), 2);
    assert!(parse_app_manifest(acf_game).is_some());

    let scanner = LocalSteamScanner;
    let (libs, manifests, disk_ids) = scanner
        .scan_libraries(std::slice::from_ref(&steam_root), &[], "linux")
        .unwrap();

    assert_eq!(libs.len(), 2);
    assert_eq!(manifests.len(), 1);
    assert_eq!(manifests[0].app_id, "1145360");
    assert_eq!(manifests[0].name, "Hades");
    assert!(manifests[0].is_installed);
    assert_eq!(disk_ids.len(), 2);

    let marker_path = extra_lib.join(DISK_METADATA_FILENAME);
    assert!(marker_path.is_file());
    let first_disk_id = manifests[0].disk_id.clone();

    // Re-scan must preserve the exact same disk_id
    let (_, manifests_second, _) = scanner.scan_libraries(&[steam_root], &[], "linux").unwrap();
    assert_eq!(manifests_second[0].disk_id, first_disk_id);

    let _ = fs::remove_dir_all(temp_root);
}
