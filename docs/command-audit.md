# Discord command review · 28 December 2026

The registration in [bot.rs](../src/bot.rs) and [chart.rs](../src/chart.rs) exposes 71 slash commands, including six groups with 33 subcommands, for 98 callable paths. Now Playing, Listening Profile and Compare Taste also have user menus. Prefix aliases route to the same handlers. Prefix-only actions include featured moderation and token removal.

Compared with the [upstream builders at ce0991e](https://github.com/fmbot-discord/fmbot/tree/ce0991e5d5f283d8e3eaf7a5e59d41a34c3ec31a/src/FMBot.Bot/Builders), especially [server neighbors](https://github.com/fmbot-discord/fmbot/blob/ce0991e5d5f283d8e3eaf7a5e59d41a34c3ec31a/src/FMBot.Bot/Builders/ArtistBuilders.cs#L2983). The review covers the registered paths in groups. It distinguishes implemented changes from retained behavior and open gaps. It is a source review with automated tests, not a live Discord acceptance run.

| Commands | Finding and disposition |
|---|---|
| affinity, taste | Artist-only neighbors excluded everyone without a shared artist. Added weighted dimensions, strongest shared artist, linked profiles, coverage and paging. Taste adds unique counts on both sides and links the other profile. [Scoring and cache limits](how-it-works.md#history-commands) |
| wk, wkalbum, wktrack, gwk, gwkalbum, gwktrack | Added each ranked listener’s share of plays in scope when there are multiple listeners. Kept crown, rank, viewer row, totals and paging. |
| server artists, albums, tracks, members | Added plays per listener to the music lists. Member totals identify the displayed cohort for all time and all active listeners for a period. Lists still cap at 15. |
| crowns, crownleaderboard, server awards, server iceberg | Leaderboard now totals crowns held by displayed leaders. Kept paged holdings, award criteria and image tiers. No historical crown transfers. |
| np, recent, profile | Added recognized playback service, timing, guest credits and MusicBrainz links to Now Playing. Profiles and summaries report recording coverage. Added indexed library size, distinct recent tracks and a period-aware album list for stored profiles. Live profiles outside the bot still show artists and tracks. |
| artist, album, track | Added share of all listens and change in plays between consecutive 30-day windows, including drops to zero. Retained first/last plays, rank and available metadata. |
| plays total, artist, album, track | Total already shows active-day pace. Entity counts now include share of listens in the requested window or indexed library. |
| top collaborations | Ranked full artist credits with the most played recording per lineup and the share of plays in the period. |
| top artists, albums, tracks | Added share of period listens to stored lists. Each credited artist can count, so shares can sum to more than 100%. |
| artisttracks, artistalbums, albumtracks, search, cover | Kept ranked breakdowns and missing-album disclosure, per-type search and linked artwork. Search and breakdowns still have fixed result limits. |
| overview, topdays, streak, streaks, gaps | Added period shares to busiest days and both dates to gaps. Kept daily pages, timezone-aware totals, run start and length. No editable streak history. |
| discoveries, discoverydate, lastlistened | Added repeat versus one-play counts, active days and the complementary first or last date. |
| pace, artistpace, milestone | Retained goal, rate, projected date and timestamped milestone track. Artist-specific milestone lookup remains a gap. |
| year, recap, receipt | Added active days, plays per active day, single-play tracks and top item shares to year and recap. Receipt keeps its compact format. |
| chart artists, albums, tracks, iceberg | Charts total the plays on visible tiles separately from lifetime plays. Kept image settings, omissions and popularity tiers. |
| overdue, comebacks, onthisday, movers, growth | Kept pace-based delay, previous listen, anniversaries, rank deltas and period graphs. No additional remote lookups. |
| obsessions, hidden, obscurity, unlinked | Added daily share to song binges and affected plays to missing recordings. Kept comparative popularity and coverage. |
| decades, listeningtime, clock | Added play count and share for the peak weekday/hour. Retained dated-track coverage and listening-time estimates. |
| persona, sessions, loyalty, roast, roulette | Added sessions per active day. Kept listening archetypes, loyalty spans, history-based commentary and rediscovery picks. |
| feedback, pins | Added displayed feedback count, links to identified pins and relative expiry for active pins. These remain read-only. |
| explore map, genres, eras, trending | Added distribution shares and explicit denominators, plus total plays in the displayed sitewide ranks. Genre counts can overlap. |
| explore fresh, recs, playlists, radio, color, yim, listeners | Recommendations and radio show matching plays and loves. Recommendations skip dislikes and prioritize unmatched recordings. Kept release dates, recordings, generated mixes, palette matches, official year data and sitewide listener results. Coverage depends on ListenBrainz. |
| featured, featuredlog | Added elapsed time to the current feature. Removed hourly odds because cover screening affects selection. Kept paged personal, server and global logs, and the prefix moderation action. |
| login, update, remove, privacy, timezone, help | Updated neighbor help. Kept account confirmation, import status, token controls and timezone selection focused on their action. |
| admin block, unblock, crownsettings, prefix, refreshmembers, selfblock, selfunblock | Retained permission checks, roster refresh and ranking exclusions. No extra member data in administrative replies. |

## Remaining differences

Upstream combines quarterly and all-time listening for affinity. LBbot uses [all-time overlap](how-it-works.md) and identifies the strongest shared artist. Scores are not interchangeable. Genre and country WhoKnows would need a consistent population-wide index. A partially warmed cache would produce misleading leaderboards. Friend lists and friend-only rankings, scrobble submission, playback controls, lyrics and Discogs integrations are separate capabilities outside these response changes.

The command modules share card rendering, graph and artwork utilities, history, identity resolution, roster checks and ingestion. No schema, token storage, permission or deployment change is required. The new cache contains public music statistics only.

## Render review

The latest pass covered 98 command paths, the three user-menu equivalents and the second affinity page. The test gallery uses generated listening histories, local API fixtures, project cover artwork and the bot’s Components V2 output. The roster refresh acknowledgement is simulated. The login modal is shown with inactive fields. The renderer approximates Discord typography and layout. At 360 and 728 CSS pixels, all 102 previews fit horizontally and the renderer recognized every component.

- **Neighbors** had a blank line between every pair of rows. The breakdown now uses Discord subtext directly under each listener. Ten results fit in a shorter message.
- **Recent** repeated the same recording and timestamp on consecutive lines. Stored history now shows each consecutive run once with its play count. The footer still counts the original listens.
- **Server lists** repeated “per listener” on every row. Each row now uses a compact average with one explanation in the footer. Album and track names can still wrap on small screens.
- **Playback and discovery** cards now distinguish a current pin’s expiry from its creation date, omit redundant “Top 3 of 3” headings and handle singular years, returns and new listens.
- **Command access** now accepts both full global album and track WhoKnows names as prefix commands. The short forms still work.

The sample gallery exercises the partial-metadata warnings for hidden gems and track charts. Ranking coverage and media availability on a live server depend on its membership, listening histories and remote services.
