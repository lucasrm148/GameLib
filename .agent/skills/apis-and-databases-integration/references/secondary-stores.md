# Epic Games, GOG & Amazon Games / Luna Reference

## 1. Epic Games Store

Epic does not provide a public library API. Prioritize **local manifest reading** first; treat web/launcher endpoints as **unofficial** and optional.

### 1.1 Installed Games (Windows — Epic Games Launcher, Local Files)
- **Manifests directory:** `C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests\`
- **Files:** All `*.item` files (standard JSON).
- **Relevant fields:**
```json
{
  "AppName": "Sugar",
  "DisplayName": "Rocket League",
  "InstallLocation": "D:\\Games\\RocketLeague",
  "LaunchExecutable": "Binaries\\Win64\\RocketLeague.exe",
  "LaunchCommand": "",
  "CatalogNamespace": "9773aa1aa54f4f7b80e44bef04986cea",
  "CatalogItemId": "530145df28a24424923f5828cc903151",
  "AppVersionString": "1.0.24",
  "bIsIncompleteInstall": false
}
```
- **Status check:** Treat `bIsIncompleteInstall: true` as incomplete/not ready rather than `Installed`.
- **Launcher URI:** `com.epicgames.launcher://apps/{CatalogNamespace}%3A{CatalogItemId}%3A{AppName}?action=launch&silent=true`

### 1.2 Installed Games (Linux — Legendary / Heroic, Local Files)
- **Legendary CLI:** `~/.config/legendary/installed.json`
- **Heroic (Native):** `~/.config/heroic/legendaryConfig/legendary/installed.json`
- **Heroic (Flatpak):** `~/.var/app/com.heroicgameslauncher.hgl/config/heroic/legendaryConfig/legendary/installed.json`
- **Structure:** JSON object keyed by `app_name`, containing `title`, `install_path`, `executable`, `launch_parameters`, and `version`.

### 1.3 Unofficial Web / Launcher Endpoints (Fragile)
- **Storefront GraphQL:** `POST https://store.epicgames.com/graphql` (`searchStoreQuery`, `getCatalogOffer`).
- **Owned Assets (OAuth):** `GET https://launcher-public-service-prod06.ol.epicgames.com/launcher/api/public/assets/Windows?label=Live` (requires `Authorization: Bearer {epic_oauth_token}`; store tokens only in OS keyring).

---

## 2. GOG / GOG Galaxy

### 2.1 GOG Galaxy Local Database (Windows — Local SQLite, Read-Only)
GOG Galaxy stores the synchronized library (installed and uninstalled) in a local SQLite database.

- **Windows path:** `C:\ProgramData\GOG.com\Galaxy\storage\galaxy-2.0.db`
- **IMPORTANT:** Always open in **read-only mode** (`mode=ro`) to avoid locking or corrupting Galaxy's active database.
- **Linux paths (Heroic GOG):**
  - Native: `~/.config/heroic/gog_store/installed.json` and `library.json`
  - Flatpak: `~/.var/app/com.heroicgameslauncher.hgl/config/heroic/gog_store/`

#### Key Tables in `galaxy-2.0.db`
- `InstalledBaseProducts`: Locally installed games (`productId`, `installationPath`, `installationDate`, `buildId`).
- `LibraryReleases`: All owned games (`releaseKey`, `productId`).
- `GamePieces`: JSON metadata blobs keyed by `releaseKey` and `gamePieceTypeId` (title, artwork, summary).
- `PlayTasks` / `PlayTaskLaunchParameters`: Launch executables and arguments by `gameReleaseKey`.

#### Example Read-Only Query (Installed Games & Launch Targets)
```sql
SELECT
    ibp.productId,
    ibp.installationPath,
    ptlp.executablePath,
    ptlp.commandLineArgs
FROM InstalledBaseProducts ibp
LEFT JOIN PlayTasks pt
    ON pt.gameReleaseKey = ('gog_' || ibp.productId) AND pt.isPrimary = 1
LEFT JOIN PlayTaskLaunchParameters ptlp
    ON ptlp.playTaskId = pt.id;
```

### 2.2 Per-Game Local Info File (Windows & Linux — DRM-Free / Offline / Heroic)
Every installed GOG game directory contains a JSON manifest:
- **File:** `goggame-{productId}.info`
- **Relevant fields:**
```json
{
  "gameId": "1207658924",
  "name": "The Witcher 3: Wild Hunt",
  "playTasks": [
    {
      "category": "game",
      "isPrimary": true,
      "name": "The Witcher 3",
      "path": "bin\\x64\\witcher3.exe",
      "arguments": ""
    }
  ]
}
```

### 2.3 GOG Web Endpoints
- **Public Product API (No Auth):** `GET https://api.gog.com/products/{productId}?expand=downloads,expanded_dlcs,description,screenshots`
  - Returns `title`, `slug`, `images.background`, `images.logo2x`, `description.full`, `links.store`.
- **Owned Product IDs (Unofficial — Web Session Cookie):** `GET https://embed.gog.com/user/data/games` -> `{ "owned": [1207658924, ...] }`.

---

## 3. Amazon Games & Amazon Luna

### 3.1 Amazon Games App (Windows — Local SQLite, Read-Only)
- **SQLite path:** `%LOCALAPPDATA%\Amazon Games\Data\Games\Sql\GameInstallInfo.sqlite`
- **IMPORTANT:** Open in **read-only mode** (`mode=ro`).
- **Query (`DbSet` table):**
```sql
SELECT
    Id,
    ProductTitle,
    InstallDirectory,
    Installed
FROM DbSet
WHERE Installed = 1;
```
- **Executable discovery:** Inside `InstallDirectory`, parse `fuel.json` (when present) for `Main.Command` and `Main.Args`.

### 3.2 Amazon Luna (Cloud Streaming — Web Shortcut)
Amazon Luna has no public library API and no local game binaries.

- **Integration type:** Web shortcut mapped to `InstallationStatus::Streaming`.
- **Launch URL format:** `https://luna.amazon.com/game/{game-slug}/{asin}` (open in default browser via OS adapter).
- **Limitations:** Automated library sync is not officially supported; any internal `gaming.amazon.com/graphql` or `luna.amazon.com/api/` endpoint is unofficial, requires session auth, and may break without notice.
