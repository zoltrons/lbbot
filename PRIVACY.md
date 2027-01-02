# Privacy

This page describes what LBbot stores, where it gets it from, and how to delete it. It covers the code in this repository. If you use an instance someone else runs, they control the server and its logs.

## What the bot stores

Everything is kept in one PostgreSQL database.

When you run `/login`:

- A keyed hash of your Discord user ID, never the ID itself. The hash is made with the bot's secret key, so without that key nobody can tell which Discord account a row belongs to.
- Your ListenBrainz username.
- Your ListenBrainz user token, encrypted (`TOKEN_V3`, see [SECURITY.md](SECURITY.md)), and the pending export ID. By default the bot keeps your token encrypted (bound to your live Discord ID, which is never stored in Postgres) so `,update full` can request official ListenBrainz exports in one command and your commands use your own ListenBrainz rate-limit bucket. During `/login` you can optionally choose **Delete after import** so the token is deleted right after the initial export verifies; you can also delete your stored token anytime without losing your history via `/privacy` (or `,deletetoken`), delete your whole account with `/remove`, or revoke the token on ListenBrainz. After a failed import the encrypted token is kept for a retry with `,update`, unless you deleted it while the import ran. The bot then tells you, as a reply to your `/login` or, after 15 minutes, in a direct message. Your Discord ID is only kept in memory for that message.

After login, the bot downloads your ListenBrainz history and keeps:

- Every listen as a timestamp, a track and an album. To recognize duplicate plays, the bot also saves playback timing and fingerprints of the submitted artist and title and the latest recording identifiers. The listens are compressed in chunks and stored by internal ids, not as text.
- Play counts per artist, album and track.
- Imported ListenBrainz feedback with the recording ID, score and time. Recommendations and radio can show your matching plays and loves in the channel where you run them. Each listen also stores an internal ID for the music service reported by your player, which powers `/sources` and Now Playing.
- The time of your newest listen, how many listens are stored, and whether your history has finished downloading.
- Whether you turned on `/privacy`.
- Your time zone, if you set one with `/timezone`.
- Your last all-time `,obscurity` score (a number from 0 to 100), if you ran it.

Artist, album and track names go into shared tables that all users point to. Those tables hold names and facts about the music (MusicBrainz ids, track lengths, release dates), with nothing that ties them to a person.

For each server where the bot sees you, the bot stores a keyed hash of the server ID, a link to your account, and your display name in that server. Only members who have logged in are saved in PostgreSQL. During a member refresh, the bot temporarily holds the incoming list in memory until it can replace the saved list. For servers, it stores the custom prefix if one was set, also under the hashed server ID.

The bot doesn't store messages. It reads a message only to check whether it starts with the prefix and a command name.

## Where the data comes from

Your listening history comes from ListenBrainz. Listens on ListenBrainz are public, so anyone can see them on listenbrainz.org whether or not you use this bot. The bot doesn't collect listening data from any other source.

Server membership and display names come from Discord. So does the avatar on `/profile`, which is asked for when the card is made and never stored.

## Who can see what

People in a server where you are a member and have logged in can see your play counts for an artist, album or track in `,w`, `,wa` and `,wt`, next to your display name in that server.

Anyone using the bot can see your ListenBrainz username and play counts in global lists (`,gw`, `,gwa`, `,gwt`). `/privacy` removes you from global lists. You still appear in lists for servers you are in.

If you ran `,obscurity` for all time, people in your servers see your score, next to your display name there, when they run it. `,servericeberg` shows a server's top artists summed over its members, without names.

Every hour the bot changes its avatar to an album cover from a random user's recent or top albums. It only picks users who haven't turned on `/privacy` and who listened in the last 30 days. The featured album, pick mode, timestamp and a link to the user's account are stored in `featured_log` so `/featured` and `/featuredlog` can show what is currently featured and past featured history (including your server display name in servers you share). Turning on `/privacy` excludes you from future picks and hides your username in global featured views; `/remove` unlinks your past entries right away.

## What the bot sends to other services

- ListenBrainz: your username, to read your listens and stats, and your token, to validate your account and request, check and download your export. Unless you choose **Delete after import** during `/login`, ListenBrainz API requests during your commands are authenticated with your own token (falling back to the bot operator's `LB_TOKEN` if you revoke it); otherwise track metadata lookups use the operator's `LB_TOKEN`. Popularity requests send MusicBrainz ids only.
- MusicBrainz, the Cover Art Archive, Apple Music (including the iTunes search) and Tidal: artist, album and track names, to find covers, artist photos and tags. These requests contain no information about you.
- Discord: the bot's replies and its avatar.

## Logs

The bot writes logs to standard output, and the person running it decides how long they are kept. It also keeps the latest log lines and the duration of recent commands and requests in memory, which the operator can read through the optional MCP server. These hold the same information as the logs, plus command names, request routes with ids, usernames and tokens replaced by placeholders, and the first words of database queries. They are kept for up to 30 days. When the operator sets `TELEMETRY_FILE`, as the provided docker-compose.yml does, they are also saved to that file every 5 minutes, so a restart keeps them. Older entries leave the file at the next save, so while the bot is stopped the file keeps what it last saved; the operator removes it by deleting the file and a leftover `.tmp` file next to it, or the whole `telemetry` volume. A log line for a text command has the command's name and a short keyed hash of your Discord user ID. It doesn't include what you typed or what the bot replied. Background jobs log your internal user number, and the hourly avatar change logs the chosen user's ListenBrainz username and album, which are public on ListenBrainz.

## How long data is kept

Your account data stays while you use the bot. Accounts that haven't run any bot command for 90 days are automatically deleted during the daily cleanup (including listening history, play counts, tokens and server memberships). When the bot is removed from a server, it deletes that server's member list and prefix.

Export downloads use an unlinked temporary file. The operating system reclaims it when the bot closes it or exits. Cover images, photos and tags are cached in memory for up to 24 hours and are gone when the bot restarts. The suggestions shown while you type a slash command (your top artists, albums and tracks with play counts) are kept in memory for up to 20 minutes, and dropped at once when you run `/remove` or `/login` again.

Server neighbors (`,aff`) caches public ListenBrainz genre counts and artist country counts by ListenBrainz username in memory for up to six hours. Countries refer to artists, not listeners. The bot clears the cached entry on `/remove`. A public lookup already in progress can still finish, but removed accounts are excluded from new server rankings.

## Deleting your data

Run `/remove confirm:True` (or `,remove confirm`). The bot deletes your account, your token if it still has it, your listening history, your play counts and your server memberships right away. If your account is being linked or its history is being updated, the bot asks you to retry after that operation finishes.

Logging in with a different ListenBrainz account deletes the history, crowns and `,obscurity` score of the previous account.

`/remove` doesn't touch logs. The person running the bot has to remove those.

Revoking or regenerating your token on [listenbrainz.org/settings](https://listenbrainz.org/settings/) stops it from working anywhere. If you chose **Delete after import**, the bot already deleted it once your history was downloaded; otherwise revoking it on ListenBrainz immediately stops the bot from using it and falls back to reading your public listens.

To download your history again, for example after importing older listens into ListenBrainz, run `/login` again.
