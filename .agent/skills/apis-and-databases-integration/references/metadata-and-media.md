# Game Metadata, Covers & Ratings Reference

All API keys and OAuth tokens must be stored in OS secure storage (never plaintext in SQLite or config files). Always cache fetched metadata and downloaded artwork locally to minimize network calls and support offline mode.

## 1. SteamGridDB API (Official — Covers, Heroes, Logos, Icons)

Ideal for local games, ROMs/emulators, and consistent visual artwork. Requires a free API key from SteamGridDB account preferences.

- **Base URL:** `https://www.steamgriddb.com/api/v2`
- **Required Header:** `Authorization: Bearer {STEAMGRIDDB_API_KEY}`

### 1.1 Search Game
- **By Name:** `GET /search/autocomplete/{term}`
- **By Steam AppID:** `GET /games/steam/{steamAppId}`
- **Result:** `data[].id` (SteamGridDB internal game ID).

### 1.2 Fetch Media by Game ID
- **Vertical Covers (Grids):** `GET /grids/game/{gameId}?dimensions=600x900&styles=alternate,material&mimes=image/png,image/jpeg`
- **Hero Banners:** `GET /heroes/game/{gameId}?dimensions=1920x620,3840x1240`
- **Transparent Logos:** `GET /logos/game/{gameId}?mimes=image/png`
- **Icons:** `GET /icons/game/{gameId}`
- **Relevant fields (`data[]`):** `url`, `thumb`, `width`, `height`, `mime`.

---

## 2. RAWG Video Games Database API (Official — Metadata & Metacritic)

Requires a free API key (`https://rawg.io/apidocs`) passed as a query parameter. Respect rate limits and attribution terms.

### 2.1 Search Games
- **Endpoint:** `GET https://api.rawg.io/api/games`
- **Query Params:** `key={RAWG_KEY}&search={query}&page_size=5`
- **Relevant fields (`results[]`):** `id`, `slug`, `name`, `released`, `background_image`, `metacritic` (0–100 integer), `platforms[].platform.slug`.

### 2.2 Game Details
- **Endpoint:** `GET https://api.rawg.io/api/games/{id_or_slug}?key={RAWG_KEY}`
- **Additional fields:** `description_raw`, `developers[].name`, `publishers[].name`, `genres[].name`, `esrb_rating.name`.

---

## 3. IGDB API (Official — Twitch / Amazon)

Comprehensive relational game database. Requires `Client-ID` and `Client-Secret` from the Twitch Developer Portal. Rate limit: 4 requests/second.

### 3.1 Authentication (OAuth2 Client Credentials)
- **Request:**
  `POST https://id.twitch.tv/oauth2/token?client_id={CLIENT_ID}&client_secret={CLIENT_SECRET}&grant_type=client_credentials`
- **Response:** `{"access_token": "...", "expires_in": 5000000, "token_type": "bearer"}` (cache and refresh before expiration).

### 3.2 Query with Apicalypse
- **Endpoint:** `POST https://api.igdb.com/v4/games`
- **Headers:**
  - `Client-ID: {CLIENT_ID}`
  - `Authorization: Bearer {ACCESS_TOKEN}`
  - `Content-Type: text/plain`
- **Body Example:**
```text
fields name, summary, first_release_date, aggregated_rating, cover.image_id, genres.name, involved_companies.company.name, involved_companies.developer;
search "Hollow Knight";
limit 5;
```
- **Cover URL:** `https://images.igdb.com/igdb/image/upload/t_cover_big/{cover.image_id}.jpg` (use `t_1080p` for high-resolution artwork).

---

## 4. Unofficial / Fragile Sources (Best-Effort Only)

> [!WARNING]
> The sources below do **not** offer stable public APIs. They frequently rotate endpoints or sit behind Cloudflare/anti-bot protection. Never attempt to bypass CAPTCHAs or anti-bot gates; treat these strictly as optional enrichments and prefer official sources (Steam Store API, RAWG, IGDB) first.

### 4.1 Metacritic
No official public API. Prefer Metacritic scores already returned by **Steam Store API** (`appdetails`) or **RAWG**.
- **Fallback (JSON-LD):** Standard HTTP `GET https://www.metacritic.com/game/{slug}/` -> parse `<script type="application/ld+json">` for `aggregateRating.ratingValue` and `ratingCount` (may be blocked by anti-bot protection).

### 4.2 OpenCritic
- **Search:** `GET https://api.opencritic.com/api/game/search?criteria={query}` -> `[{ "id": 1234, "name": "...", "dist": 0.1 }]`.
- **Details:** `GET https://api.opencritic.com/api/game/{id}` -> `topCriticScore` (0–100), `percentRecommended` (0–100), `tier` (`"Mighty"`, `"Strong"`, `"Fair"`, `"Weak"`).
- **Note:** Direct domain requests may hit Cloudflare/CORS limits; an official RapidAPI tier (`opencritic-api.p.rapidapi.com`) exists if reliable access is required.

### 4.3 HowLongToBeat
- **Endpoint:** `POST https://howlongtobeat.com/api/search` (note: HLTB frequently appends a rotating hash suffix to the search path and enforces `Referer` / `Origin` checks).
- **Expected Payload:**
```json
{
  "searchType": "games",
  "searchTerms": ["Elden", "Ring"],
  "searchPage": 1,
  "size": 5
}
```
- **Relevant fields (`data[]`):** `game_id`, `game_name`, `comp_main` (main story seconds), `comp_plus` (main + extras seconds), `comp_100` (completionist seconds).
