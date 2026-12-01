---
name: apis-and-databases-integration
description: >-
  Use this skill when implementing or investigating storefront integrations
  (Steam, Epic Games, GOG, Amazon Games/Luna), reading local launcher files or
  SQLite databases, or fetching game metadata, covers, and ratings (SteamGridDB,
  RAWG, IGDB, Metacritic, OpenCritic, HowLongToBeat).
---

# Storefront APIs, Local Databases & Metadata Integration

This skill provides verified technical references for integrating external game stores, reading local launcher state on Windows and Linux, and enriching game metadata/media in **Gaming Organization**.

## Architecture & Security Rules

Before implementing any integration from the references below, enforce these project invariants:

1. **Isolation**: Each store or metadata provider must live in an independent adapter under `crates/adapters/` implementing traits defined in `crates/core/src/ports/`. Unavailability of one provider must never break the rest of the app.
2. **Classify Every Method**: Document whether the integration uses an **official API**, **public endpoint**, **local file/DB reading**, **community/unofficial endpoint**, or **web/streaming shortcut**.
3. **Credentials & Tokens**: Never store API keys, OAuth tokens, or session cookies in plaintext in SQLite, config files, or logs. Always use OS secure storage (Linux Secret Service/Keyring, Windows Credential Manager).
4. **Read-Only Access to External Databases**: Always open third-party launcher SQLite databases (GOG Galaxy, Amazon Games) in **read-only mode** (`mode=ro`) to prevent locking or corrupting the launcher's live database.
5. **Safe Launching**: Never concatenate shell strings to launch games or URIs. Delegate URI and process launching through `crates/adapters/src/{linux,windows}/`.
6. **Graceful Degradation**: Unofficial endpoints (Metacritic, OpenCritic, HowLongToBeat, internal GraphQL APIs) may rate-limit or change without notice. Never attempt to bypass anti-bot/CAPTCHA challenges; degrade gracefully and prioritize official/local sources.

## References

Read only the reference file relevant to the current integration task:

- **[Steam Integration](./references/steam.md)** — Steam Web API (`GetOwnedGames`, `GetPlayerAchievements`), Steam Store API (`appdetails`), Steam CDN cover/hero URLs, local `libraryfolders.vdf` & `appmanifest_*.acf` parsing (Windows & Linux/Flatpak), and `steam://` URI launching.
- **[Secondary Stores (Epic, GOG, Amazon)](./references/secondary-stores.md)** — Epic Games `.item` manifests & Heroic/Legendary paths, GOG Galaxy `galaxy-2.0.db` SQLite schema & `goggame-*.info`, Amazon Games `GameInstallInfo.sqlite`, and Amazon Luna streaming shortcuts.
- **[Game Metadata, Covers & Ratings](./references/metadata-and-media.md)** — SteamGridDB v2, RAWG API, IGDB (Twitch OAuth2 + Apicalypse), and unofficial rating/playtime sources (Metacritic, OpenCritic, HowLongToBeat).
