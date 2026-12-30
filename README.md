# LBbot

LBbot is a Discord bot for [ListenBrainz](https://listenbrainz.org), modeled on [fmbot](https://github.com/fmbot-discord/fmbot). It shows what you are listening to and who else in your server listens to the same artist, album or track.

[Add LBbot to your server](https://discord.com/oauth2/authorize?client_id=1575552236925493248) · [Website and command preview](https://zoltrons.github.io/lbbot/)

## Commands

The default prefix is `,` (so it doesn't clash with fmbot's `.`). Use `/help` for clickable slash commands.
Personal and global commands also work in direct messages with the bot.

| Command | What it does |
|---|---|
| `/login` | Connect your ListenBrainz account with your user token. Slash only, so the token stays private. |
| `/search` · `,sr radiohead creep` | Search your stored artists, albums and tracks. All words must match. Up to five results per category, ordered by plays. |
| `/artisttracks` · `,at Radiohead` | Your most played tracks by this artist |
| `/artistalbums` · `,aa Radiohead` | Your most played albums by this artist |
| `/albumtracks` · `,abt Radiohead - OK Computer` | Your most played tracks on this album |
| `/cover` · `,co Radiohead - OK Computer` | Show the album artwork |
| `/plays total` · `,total month` | Play count, active days and average plays per active day |
| `/plays artist`, `/plays album`, `/plays track` | Counts for one artist, album or track, optionally filtered by period |
| `/topdays` · `,topdays year` | Your ten busiest listening days, in your time zone |
| `,np` | Your current or last played track |
| `,np name` `,r name` `,ta week name` `,profile name` | The same for any ListenBrainz user, also people not on the bot (slash: `lb-user`). Straight from ListenBrainz: now playing, recent listens, its daily top stats and listen count |
| `/profile` · `,profile @user month` | Totals, pinned track, and the top five artists, albums and tracks (default: all time). A menu on the card switches the period |
| `,w` `,wa` `,wt` | Who in this server listens to an artist, album or track |
| `,gw` `,gwa` `,gwt` | The same across everyone on the bot |
| `,o` | Your last four weeks day by day: plays, genres and top artist, album and track, with page buttons |
| `,streak` `,streaks` | Your current streak, and your longest ones |
| `,gaps` | What you came back to after the longest break |
| `,discoveries` | Artists, albums or tracks you discovered recently |
| `,dd` `,ll` | When you first / last listened to an artist (`,dda` `,ddt` `,lla` `,llt` for albums and tracks) |
| `,pace` `,apc` | When you'll reach a play count, overall or for an artist (`,pace 50000`, `,apc 1000 Radiohead`) |
| `,ms` | Your nth listen (`,ms 10000`) |
| `,year` `,recap` | Summary of a year or a period |
| `,receipt` | Your top tracks as a receipt |
| `,iceberg` | Your top artists drawn on an iceberg, deeper for those fewer ListenBrainz users listen to |
| `,c` `,ac` `,tc` | An image chart of your top albums, artists or tracks, with fmbot's options (`,c 4x4 month nt pc s`, `,aoty 2023`), with an Edit button that reopens the settings |
| `,taste @user` | Compare your taste with someone |
| `,aff` | Server neighbors by shared artists, genres and artist countries |
| `,collabs month` | Your most played artist lineups and their top recordings |
| `,od` | Overdue: what you used to play often and, at your usual pace, should have played again |
| `,comebacks` `,movers` | What you came back to after a break, and what climbed your all-time top, in a period |
| `,otd` | This date in earlier years, and songs released on it |
| `,obsessions` | Your biggest days with one song, and artists you know for one song |
| `,hidden` | Your tracks with the biggest share of all their ListenBrainz listens |
| `,ug` | How underground your artists are (0-100), ranked against the server |
| `,sice` | The server's top artists on an iceberg |
| `,growth` `,decades` `,clock` | Charts: plays per year or month, by release decade, by weekday and hour |
| `,lt` | Listening time, from track lengths |
| `,unlinked` | Your top tracks without a verified MusicBrainz recording ID |
| `,loved` `,hated` `,pins` | ListenBrainz loved/hated recording feedback and pinned tracks with blurbs (slash: `/feedback`, `/pins`) |
| `,fresh` `,map` `,recs` `,jams` `,radio` `,color` `,yim` | ListenBrainz discovery: fresh releases, artist country map, CF recommendations (unplayed first, dislikes removed), Weekly Jams, LB Radio (with matching plays and loves), cover color search & Year in Music (slash: `/explore`) |
| `/featured` · `/featuredlog` (`,fl`, `,rf`) | Show the currently featured album ([automatic cover tag checks](docs/how-it-works.md#the-bots-avatar)) and User / Members / Global featured history |
| `/timezone` | The time zone your days and hours are counted in; suggests the one for your Discord language |
| `,update` | Fetch new listens, check the newest page for edits/deletions, and auto-backfill missing metadata if an unexpired export is already available |
| `,update full` | Rebuild full history, reusing your latest unexpired ListenBrainz export + `/listens` catch-up (falls back to a new export if stale) |
| `,update fresh` | Force a brand-new ListenBrainz export (for older edits or deletions not reflected in an existing export) |
| `,privacy` `,deletetoken` | Show or hide yourself in global lists, or delete your stored token while keeping your history |
| `,remove` | Delete your account and data |
| `/admin prefix` | Change the server's prefix (needs Manage Server) |
| `/admin refreshmembers` | Reload the server's member list (needs Manage Server) |

The three breakdowns show up to 15 items and their share of all matching plays. They and the individual play counts default to all time. Pick `time-period` on Discord or start a text query with `period:`, e.g. `,at period:month Radiohead` or `,ap period:14d Radiohead`. Omit the name to use the current or last track. For total plays use `,total`. The existing `,p` still counts a single track.

Without an argument, `,w`, `,wa` and `,wt` use the track you are playing. With one, they take `Artist` or `Artist - Name`. The same goes for `,dd`, `,ll` and `,apc`. Commands over a period take `week`, `month`, `quarter`, `half`, `year`, `alltime` or a number of days like `90d`; `,streaks`, `,gaps`, `,discoveries`, `,od`, `,comebacks` and `,movers` also take `artists`, `albums` or `tracks`.

After you log in, the bot imports your ListenBrainz export (including `feedback.jsonl`) and by default keeps your token encrypted (`TOKEN_V3`, bound to your live Discord ID) so `,update full` runs official ListenBrainz exports in one command and your commands use your own LB token — or deletes it right after import if you pick the optional **Delete after import** mode during `/login`. If an import fails, the encrypted token is retained for `,update` to retry. After a successful import, `,update` fetches recent listens and compares what is stored with ListenBrainz's count; if drastic drift is detected, the bot prompts you to re-export. Counts keep a consistent standard across leaderboards: skips (under 30 seconds or half the track) and one play sent twice (two scrobblers, or overlapping Last.fm and Spotify imports) are stored but not counted, and `,update` says how many. A ListenBrainz account can only be linked to one Discord account at a time.

## Running it

The bot needs the Server Members and Message Content intents, enabled under Bot in the Discord Developer Portal.
Enable User Install under Installation if you also want slash commands to work in DMs with other users and group DMs.

GitHub Actions publishes an image for linux/arm64 at `ghcr.io/zoltrons/lbbot`. To run it with Postgres on a server:

```sh
cp .env.example .env   # fill in the values; for TOKEN_KEY run: openssl rand -base64 32
docker compose up -d
```

`LB_TOKEN` is your own ListenBrainz user token. ListenBrainz requires a token for the metadata lookups behind the cover images, and the bot uses yours instead of keeping users' tokens.

Keep `TOKEN_KEY` safe and don't change it. The database stores only keyed hashes of Discord ids, so with a different key the bot can't recognize anyone. It refuses to start instead, and a new key means a new database where everyone logs in again.

## Development

You need Rust and a Postgres database. On macOS, `scripts/dev-db.sh` starts one with Apple's `container` tool and prints its `DATABASE_URL`.

```sh
scripts/dev-db.sh
DISCORD_TOKEN=... LB_TOKEN=... TOKEN_KEY=... DATABASE_URL=... cargo run
TEST_DATABASE_URL=postgres://postgres:dev@127.0.0.1:55432/postgres cargo test --features db-tests
```

Database tests are gated behind `--features db-tests` and require `TEST_DATABASE_URL` to be set. Point it at a separate database, because the tests write sample data. Tests that call the real ListenBrainz API are ignored by default and run with `cargo test -- --ignored`.

### Telemetry and the MCP server

The bot times every command, Discord REST call, outside HTTP request (ListenBrainz, MusicBrainz, covers) and database query, and keeps them for 30 days with the log lines, plus the current gateway heartbeat latency. With `TELEMETRY_FILE` set (docker-compose.yml does), the log lines and timings are saved every 5 minutes (when changed) and on shutdown, so a restart keeps them; heartbeat latency and gateway event counts start over. Set `MCP_TOKEN` (`openssl rand -hex 32`) to serve them over MCP at `/mcp`. A coding agent can then read logs, p50/p95/p99 timings, per-command traces, PostgreSQL storage/query stats (`db_stats`) and cache/quota utilization (`cache_stats`), post test cards to a Discord channel, and run commands as the bot owner. Commands that change the owner's account or settings are refused, but `update` still fetches the owner's new listens.

Every request needs the token. Keeping the port off the internet is up to the bind address and port mapping: outside Docker the server listens on `127.0.0.1:8787` (`MCP_ADDR` changes that), and the compose file publishes it only on the VPS's `127.0.0.1:8787`. Don't bind it to a public address. Reach it from your machine through an SSH tunnel, with the same token set in your local shell:

```sh
ssh -f -N -L 8787:127.0.0.1:8787 your-vps   # -f keeps the tunnel open in the background
export MCP_TOKEN=...                        # the value from the VPS's .env
claude mcp add --transport http lbbot-prod http://127.0.0.1:8787/mcp --header "Authorization: Bearer $MCP_TOKEN"
```

To connect by a LAN address instead, change `127.0.0.1:8787:8787` in docker-compose.yml to that address (e.g. `192.168.1.10:8787:8787`) and list it in `MCP_ALLOWED_HOSTS` (comma-separated); the server refuses any other `Host`. The token then crosses the network as plain HTTP, so only do this on a network you trust.

Without `TELEMETRY_FILE`, the buffers are cleared on restart.

[docs/how-it-works.md](docs/how-it-works.md) explains how history is fetched, how names are matched and how the data is stored.

[CONTRIBUTING.md](CONTRIBUTING.md) explains how to send a pull request. [PRIVACY.md](PRIVACY.md) lists what the bot stores and how to delete it. [SECURITY.md](SECURITY.md) covers token encryption and how to report a vulnerability.

| Path | Contents |
|---|---|
| `src/main.rs` | Startup and gateway shards |
| `src/bot.rs` | Commands and Discord events |
| `src/ingest.rs` | History download and updates |
| `src/lb.rs` | ListenBrainz and MusicBrainz client, rate limiting |
| `src/db.rs` | All SQL |
| `src/hist.rs` `src/fun.rs` | History and stats commands; math in `src/stats.rs` |
| `src/meta.rs` | MusicBrainz ids, track facts and popularity for the stats |
| `src/tz.rs` | Users' time zones |
| `src/draw.rs` `src/iceberg.rs` `src/graph.rs` `src/chart.rs` | Pictures |
| `src/history.rs` | Compressed history format |
| `src/crypto.rs` | Token encryption |
| `src/telemetry.rs` `src/mcp.rs` | In-memory logs and timings, development MCP server |
| `migrations/` | Database schema |

## License

LBbot is free software under the [GNU Affero General Public License v3.0](LICENSE) or later. If you run a modified version for other people, for example as a public Discord bot, you have to share its source code under the same license.
