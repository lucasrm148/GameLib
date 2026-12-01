# Steam Integration Reference

## 1. Steam Web API (Official — Requires API Key)

Requires a **Steam Web API Key** (`https://steamcommunity.com/dev/apikey`, stored in OS secure storage) and the user's 17-digit **SteamID64**. The user's Steam profile and Game Details privacy setting must be public.

### 1.1 List Owned Games (`GetOwnedGames`)
Returns owned games and accumulated playtime.

- **Endpoint:** `GET https://api.steampowered.com/IPlayerService/GetOwnedGames/v0001/`
- **Query Params:**
  - `key`: `{STEAM_WEB_API_KEY}`
  - `steamid`: `{STEAM_ID_64}`
  - `include_appinfo`: `1` (includes `name`, `img_icon_url`)
  - `include_played_free_games`: `1` (required to include played F2P games)
  - `format`: `json`
- **Relevant JSON fields:**
```json
{
  "response": {
    "game_count": 142,
    "games": [
      {
        "appid": 730,
        "name": "Counter-Strike 2",
        "playtime_forever": 12450,
        "playtime_windows_forever": 12000,
        "playtime_linux_forever": 450,
        "rtime_last_played": 1732500000,
        "img_icon_url": "8dbc71957312bbd3baea65848b545be9eae2a355"
      }
    ]
  }
}
```
- **Icon URL:** `https://media.steampowered.com/steamcommunity/public/images/apps/{appid}/{img_icon_url}.jpg`

### 1.2 User Achievements (`GetPlayerAchievements`)
- **Endpoint:** `GET https://api.steampowered.com/ISteamUserStats/GetPlayerAchievements/v0001/`
- **Query Params:** `key`, `steamid`, `appid`, `l` (`english` or `brazilian`)

---

## 2. Steam Store API (Public — No API Key)

Public endpoint for metadata and Metacritic scores. Subject to strict IP rate limiting (~200 requests per 5 minutes). Cache results locally in SQLite.

- **Endpoint:** `GET https://store.steampowered.com/api/appdetails`
- **Query Params:**
  - `appids`: `{appid}` (single AppID recommended when combined with filters)
  - `l`: `english` or `brazilian` (note: `portuguese` returns PT-PT; use `brazilian` for PT-BR)
  - `cc`: `US` or `BR`
- **Relevant JSON fields (`{appid}.data`):**
```json
{
  "730": {
    "success": true,
    "data": {
      "type": "game",
      "name": "Counter-Strike 2",
      "steam_appid": 730,
      "short_description": "...",
      "header_image": "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/730/header.jpg",
      "developers": ["Valve"],
      "publishers": ["Valve"],
      "metacritic": {
        "score": 81,
        "url": "https://www.metacritic.com/game/pc/counter-strike-global-offensive"
      },
      "genres": [{ "id": "1", "description": "Action" }],
      "release_date": {
        "coming_soon": false,
        "date": "21 Aug, 2012"
      }
    }
  }
}
```

---

## 3. Direct Steam CDN Media URLs (Public — No API Key)

For any valid `appid`, standard library artwork can be fetched directly and cached locally on disk:

- **Vertical Cover (600x900 @2x):** `https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{appid}/library_600x900_2x.jpg`
- **Vertical Cover (Fallback):** `https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{appid}/library_600x900.jpg`
- **Hero Banner (1920x620):** `https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{appid}/library_hero.jpg`
- **Transparent Logo:** `https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{appid}/logo.png`
- **Horizontal Header (460x215):** `https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{appid}/header.jpg`

---

## 4. Local File Discovery (VDF / ACF — Offline, No Auth)

Steam local metadata uses Valve's **KeyValues (VDF)** hierarchical text format.

### 4.1 Steam Root Directories
- **Windows:**
  - Default: `C:\Program Files (x86)\Steam`
  - Registry (custom install paths): `HKCU\Software\Valve\Steam` -> `SteamPath`
- **Linux:**
  - Native: `~/.local/share/Steam` or `~/.steam/steam`
  - Flatpak: `~/.var/app/com.valvesoftware.Steam/.local/share/Steam`

### 4.2 Discover Library Folders (`libraryfolders.vdf`)
- **Path:** `{STEAM_ROOT}/steamapps/libraryfolders.vdf`
- **Structure:** Numbered entries (`"0"`, `"1"`, ...) containing `"path"` (library root, e.g., `D:\\SteamLibrary`) and an `"apps"` map listing installed `appid`s on that drive.

### 4.3 Detect Installed Games (`appmanifest_{appid}.acf`)
For each library root in `libraryfolders.vdf`, parse all `appmanifest_*.acf` files inside `{LIBRARY_PATH}/steamapps/`.

- **Critical `.acf` fields:**
  - `"appid"`: Numeric Steam AppID.
  - `"name"`: Game display name.
  - `"installdir"`: Subdirectory under `{LIBRARY_PATH}/steamapps/common/{installdir}`.
  - `"StateFlags"`: Integer bitmask. Check bitwise `(state_flags & 4) != 0` (`StateFullyInstalled`) rather than exact `== 4`, since additional update/flag bits may be set simultaneously.
  - `"LastUpdated"`: Unix timestamp of the last update.

### 4.4 Launching via URI Protocol
Delegate execution to the Steam client to preserve DRM, Proton (Linux), cloud saves, and overlay:
- **URI:** `steam://rungameid/{appid}`
- **Execution:** Open via OS adapter (`xdg-open` on Linux, `ShellExecute`/opener on Windows) without shell command concatenation.
