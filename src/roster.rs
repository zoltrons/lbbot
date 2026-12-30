//! Server member lists: which registered users are in which server, kept current from gateway events.
//! `RosterGate` decides when a list is trustworthy enough to read; commands read through `roster_read`.

use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, atomic::{AtomicU64, Ordering}},
    time::{Duration, Instant},
};

use anyhow::Result;
use twilight_gateway::{Event, MessageSender};
use twilight_model::{gateway::payload::outgoing::RequestGuildMembers, id::{Id, marker::GuildMarker}};

use crate::bot::{Bot, Ctx, display_name};

const COMMAND_MEMBERSHIP_TTL: Duration = Duration::from_secs(15 * 60);

#[derive(Default)]
pub(crate) struct MemberState {
    refresh: Option<MemberRefresh>,
    departures: HashMap<i64, Instant>,
    refreshed: Option<Instant>,
    known: HashMap<i64, String>,
}

impl MemberState {
    fn accepts_command(&self, user: i64, received: Instant) -> bool {
        received.elapsed() < COMMAND_MEMBERSHIP_TTL
            && self.refreshed.is_none_or(|completed| completed < received)
            && self.departures.get(&user).is_none_or(|left| *left < received)
    }
}

#[derive(Default)]
pub(crate) struct RosterGate {
    shard_guilds: HashMap<u32, HashSet<i64>>,
    pending: HashMap<i64, usize>,
    ready: HashMap<i64, u64>,
    revision: u64,
    repairs: HashMap<i64, (Instant, Repair)>,
    cleanup: HashSet<i64>,
    recovery_lifecycle: HashMap<i64, Instant>,
    enqueued: u64,
    coalesced: u64,
    overflows: u64,
    repairs_started: u64,
    max_pending: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Repair {
    Refresh,
    Overflow,
    Join(String),
    Unavailable,
    Leave,
}

impl Repair {
    fn coalesces(&self) -> bool {
        *self != Self::Refresh
    }
}

impl RosterGate {
    // Stored guild IDs are hashed, so we cannot assign them back to individual shards.
    fn ready_snapshot(&mut self, shard: u32, total: u32, live: HashSet<i64>) -> Option<HashSet<i64>> {
        self.shard_guilds.insert(shard, live);
        if self.shard_guilds.len() != total as usize {
            return None;
        }
        // A shard can be empty. Never erase every stored crown on an empty global snapshot.
        let all: HashSet<_> = self.shard_guilds.drain().flat_map(|(_, ids)| ids).collect();
        (!all.is_empty()).then_some(all)
    }

    pub(crate) fn enqueue(&mut self, guild: i64, invalidate: bool) {
        *self.pending.entry(guild).or_default() += 1;
        self.enqueued += 1;
        let total_pending: usize = self.pending.values().sum();
        self.max_pending = self.max_pending.max(total_pending);
        self.revision += 1;
        if invalidate {
            self.ready.remove(&guild);
        } else if let Some(revision) = self.ready.get_mut(&guild) {
            *revision = self.revision;
        }
    }

    pub(crate) fn record_coalesced(&mut self) {
        self.coalesced += 1;
    }

    pub(crate) fn record_overflow(&mut self) {
        self.overflows += 1;
    }

    pub(crate) fn stats(&self) -> serde_json::Value {
        let pending_events: usize = self.pending.values().sum();
        serde_json::json!({
            "pending_events": pending_events,
            "pending_guilds": self.pending.len(),
            "max_pending": self.max_pending,
            "queued_repairs": self.repairs.len(),
            "ready_guilds": self.ready.len(),
            "enqueued": self.enqueued,
            "coalesced": self.coalesced,
            "overflows": self.overflows,
            "repairs_started": self.repairs_started,
        })
    }

    pub(crate) fn complete(&mut self, guild: i64) {
        if let Some(n) = self.pending.get_mut(&guild) {
            *n -= 1;
            if *n == 0 {
                self.pending.remove(&guild);
            }
        }
    }

    pub(crate) fn recover_event(&mut self, guild: i64, event: &Event, received: Instant) {
        use twilight_model::gateway::payload::incoming::GuildCreate;
        let repair = match event {
            Event::GuildCreate(g) => match &**g {
                GuildCreate::Available(g) => Repair::Join(g.name.clone()),
                GuildCreate::Unavailable(_) => Repair::Unavailable,
            },
            Event::GuildDelete(g) if g.unavailable.unwrap_or(false) => Repair::Unavailable,
            Event::GuildDelete(_) => Repair::Leave,
            _ if self.coalescing(guild) => return,
            _ => Repair::Overflow,
        };
        self.schedule_recovery(guild, repair, received);
    }

    fn schedule_recovery(&mut self, guild: i64, repair: Repair, received: Instant) {
        if repair == Repair::Leave {
            self.cleanup.insert(guild);
        }
        self.ready.remove(&guild);
        if repair != Repair::Overflow {
            if self.recovery_lifecycle.get(&guild).is_some_and(|&latest| latest > received) {
                return;
            }
            self.recovery_lifecycle.insert(guild, received);
        }
        self.repairs.insert(guild, (Instant::now(), repair));
    }

    pub(crate) fn coalescing(&self, guild: i64) -> bool {
        self.cleanup.contains(&guild) || self.repairs.get(&guild).is_some_and(|(_, repair)| repair.coalesces())
    }

    pub(crate) fn retry(&mut self, guild: i64, repair: Repair, cleanup: bool) {
        if cleanup || repair == Repair::Leave {
            self.cleanup.insert(guild);
        }
        self.ready.remove(&guild);
        let due = Instant::now() + Duration::from_secs(5);
        match self.repairs.entry(guild) {
            std::collections::hash_map::Entry::Occupied(mut entry)
                if !entry.get().1.coalesces() || (cleanup && entry.get().1 == Repair::Overflow) =>
            {
                let deadline = entry.get().0.min(due);
                entry.insert((deadline, repair));
            }
            std::collections::hash_map::Entry::Vacant(entry) => { entry.insert((due, repair)); }
            _ => {}
        }
    }

    pub(crate) fn next_repair(&mut self, shard: u32, total: u32, active: &HashSet<i64>) -> Option<(i64, Repair, bool)> {
        let (&guild, _) = self.repairs.iter().filter(|(guild, (due, _))| {
            (**guild as u64 >> 22) % u64::from(total) == u64::from(shard)
                && !active.contains(guild)
                && *due <= Instant::now()
                && !self.pending.contains_key(guild)
        }).min_by_key(|(_, (due, _))| *due)?;
        let (_, repair) = self.repairs.remove(&guild)?;
        self.recovery_lifecycle.remove(&guild);
        self.repairs_started += 1;
        Some((guild, repair, self.cleanup.remove(&guild)))
    }

    pub(crate) fn mark_ready(&mut self, guild: i64) {
        if self.coalescing(guild) { return; }
        self.repairs.remove(&guild);
        self.revision += 1;
        self.ready.insert(guild, self.revision);
    }

    fn ticket(&self, guild: i64) -> Option<u64> {
        if self.pending.contains_key(&guild) {
            return None;
        }
        self.ready.get(&guild).copied()
    }
}

struct MemberRefresh {
    nonce: String,
    started: Instant,
    chunks: HashSet<u32>,
    members: HashMap<i64, String>,
    changes: HashMap<i64, Option<String>>,
}

impl MemberRefresh {
    fn complete(&mut self, index: u32, count: u32, members: impl IntoIterator<Item = (i64, String)>) -> bool {
        if index >= count || !self.chunks.insert(index) {
            return false;
        }
        self.members.extend(members);
        if self.chunks.len() != count as usize {
            return false;
        }
        for (id, name) in self.changes.drain() {
            if let Some(name) = name {
                self.members.insert(id, name);
            } else {
                self.members.remove(&id);
            }
        }
        true
    }
}

impl Bot {
    /// Guild and member events: keep names, prefixes and member lists current.
    pub(crate) async fn on_roster_event(&self, event: Event, sender: &MessageSender) -> Result<()> {
        match event {
            Event::GuildCreate(g) => {
                let id = g.id();
                self.roster_gate.lock().unwrap().ready.remove(&(id.get() as i64));
                self.member_state(id.get() as i64).lock_owned().await.refresh = None;
                let twilight_model::gateway::payload::incoming::GuildCreate::Available(g) = &*g else {
                    let mut gate = self.roster_gate.lock().unwrap();
                    if !gate.coalescing(id.get() as i64) { gate.repairs.remove(&(id.get() as i64)); }
                    return Ok(());
                };
                self.guild_names.write().unwrap().insert(id.get() as i64, g.name.clone());
                self.refresh_guild(id, sender).await
            }
            // `unavailable` means an outage; otherwise the bot was removed and keeps nothing about the server.
            Event::GuildDelete(g) => {
                let id = g.id.get() as i64;
                {
                    let mut gate = self.roster_gate.lock().unwrap();
                    gate.ready.remove(&id);
                    if !gate.coalescing(id) { gate.repairs.remove(&id); }
                }
                if g.unavailable.unwrap_or(false) {
                    self.member_state(id).lock_owned().await.refresh = None;
                    return Ok(());
                }
                self.forget_guild(id).await
            }
            Event::GuildUpdate(g) => {
                self.guild_names.write().unwrap().insert(g.id.get() as i64, g.name.clone());
                Ok(())
            }
            Event::MemberChunk(c) => {
                let guild = c.guild_id.get() as i64;
                let mut state = self.member_state(guild).lock_owned().await;
                if let Some(refresh) = state.refresh.as_mut()
                    && c.nonce.as_deref() == Some(refresh.nonce.as_str())
                    && refresh.complete(c.chunk_index, c.chunk_count, c.members.iter().map(|m| {
                        (m.user.id.get() as i64, display_name(&m.user, m.nick.as_deref()))
                    }))
                {
                    let refresh = state.refresh.take().expect("refresh just completed");
                    self.db().replace_members(guild, refresh.members.into_iter().collect()).await?;
                    state.known.clear();
                    state.refreshed = Some(Instant::now());
                    self.roster_gate.lock().unwrap().mark_ready(guild);
                }
                Ok(())
            }
            Event::MemberAdd(m) => {
                let name = display_name(&m.member.user, m.member.nick.as_deref());
                self.member_change(m.guild_id.get() as i64, m.member.user.id.get() as i64, Some(name)).await
            }
            Event::MemberUpdate(m) => {
                let name = display_name(&m.user, m.nick.as_deref());
                self.member_change(m.guild_id.get() as i64, m.user.id.get() as i64, Some(name)).await
            }
            Event::MemberRemove(m) => self.member_change(m.guild_id.get() as i64, m.user.id.get() as i64, None).await,
            _ => Ok(()),
        }
    }

    async fn refresh_guild(&self, id: Id<GuildMarker>, sender: &MessageSender) -> Result<()> {
        if let Some(prefix) = self.db().prefix(id.get() as i64).await? {
            self.prefixes.write().unwrap().insert(id.get() as i64, prefix);
        }
        self.request_members(id, sender).await
    }

    pub(crate) async fn repair_roster(&self, guild: i64, repair: Repair, cleanup: bool, sender: &MessageSender) {
        if repair.coalesces() || cleanup {
            self.member_state(guild).lock_owned().await.refresh = None;
        }
        if cleanup && let Err(error) = self.forget_guild(guild).await {
            tracing::warn!(guild = %self.db().1.log_id(guild), error = %crate::bot::redacted(error.as_ref()), "couldn't discard previous server installation");
            self.roster_gate.lock().unwrap().retry(guild, repair, true);
            return;
        }
        let id = Id::new(guild as u64);
        let result = match &repair {
            Repair::Leave | Repair::Unavailable => Ok(()),
            Repair::Join(name) => {
                self.guild_names.write().unwrap().insert(guild, name.clone());
                self.refresh_guild(id, sender).await
            }
            Repair::Refresh | Repair::Overflow => self.refresh_guild(id, sender).await,
        };
        if let Err(error) = result {
            tracing::warn!(guild = %self.db().1.log_id(guild), error = %crate::bot::redacted(error.as_ref()), "couldn't repair server roster");
            self.roster_gate.lock().unwrap().retry(guild, Repair::Refresh, false);
        }
    }

    // Record READY before accepting another gateway event. A later join must follow any pending removal.
    pub(crate) fn reconcile_ready(
        &self, shard: u32, total: u32, mut live: HashSet<i64>, received: Instant,
    ) -> Option<HashSet<i64>> {
        let stale: Vec<_> = self.guild_names.read().unwrap().keys().copied()
            .filter(|&g| (g as u64 >> 22) % u64::from(total) == u64::from(shard) && !live.contains(&g))
            .collect();
        let mut gate = self.roster_gate.lock().unwrap();
        for guild in stale {
            if live.is_empty() {
                gate.schedule_recovery(guild, Repair::Unavailable, received);
            } else {
                gate.schedule_recovery(guild, Repair::Leave, received);
                // The roster worker owns this removal. Don't delete a rejoin in the offline sweep.
                live.insert(guild);
            }
        }
        gate.ready_snapshot(shard, total, live)
    }

    pub(crate) async fn discard_offline_guilds(&self, live: HashSet<i64>) -> Result<()> {
        let (tx, departed) = self.departed_guilds(&live).await?;
        let servers = crate::db::Db::forget_departed(tx, departed).await?;
        if servers > 0 {
            tracing::info!(servers, "discarded servers left while offline");
        }
        Ok(())
    }

    /// Hashes of stored servers the bot is no longer in: it was removed while it was offline.
    async fn departed_guilds(&self, live_guilds: &HashSet<i64>) -> Result<(crate::db::Tx<'static>, Vec<i64>)> {
        let (tx, stored) = self.db().stored_guilds().await?;
        // Read after the stored ones: a server joined since READY has its name here before anything is stored for it.
        let names = self.guild_names.read().unwrap();
        let live: HashSet<i64> = live_guilds.iter().chain(names.keys()).map(|&g| self.db().1.id(g)).collect();
        Ok((tx, stored.into_iter().filter(|g| !live.contains(g)).collect()))
    }

    async fn forget_guild(&self, guild: i64) -> Result<()> {
        self.guild_names.write().unwrap().remove(&guild);
        self.prefixes.write().unwrap().remove(&guild);
        let mut state = self.member_state(guild).lock_owned().await;
        state.refresh = None;
        state.known.clear();
        state.refreshed = Some(Instant::now());
        self.db().forget_guild(guild).await
    }

    pub(crate) async fn request_members(&self, guild: Id<GuildMarker>, sender: &MessageSender) -> Result<()> {
        static NEXT_NONCE: AtomicU64 = AtomicU64::new(0);
        let key = guild.get() as i64;
        let mut state = self.member_state(key).lock_owned().await;
        let timeout = Duration::from_secs(120);
        if let Some(refresh) = &state.refresh
            && refresh.started.elapsed() < timeout
        {
            self.roster_gate.lock().unwrap().repairs.entry(key).or_insert((refresh.started + timeout, Repair::Refresh));
            return Ok(());
        }
        let nonce = NEXT_NONCE.fetch_add(1, Ordering::Relaxed).to_string();
        sender.command(&RequestGuildMembers::builder(guild).nonce(&nonce).query("", None))?;
        let started = Instant::now();
        self.roster_gate.lock().unwrap().repairs.entry(key).or_insert((started + timeout, Repair::Refresh));
        state.refresh = Some(MemberRefresh {
            nonce, started, chunks: HashSet::new(), members: HashMap::new(), changes: HashMap::new(),
        });
        Ok(())
    }

    pub(crate) fn prune_member_refreshes(&self) {
        self.members.lock().unwrap().retain(|_, cell| {
            if Arc::strong_count(cell) > 1 {
                return true;
            }
            let mut state = cell.try_lock().expect("membership lock has no other owners");
            if state.refresh.as_ref().is_some_and(|r| r.started.elapsed() >= Duration::from_secs(120)) {
                state.refresh = None;
            }
            state.departures.retain(|_, t| t.elapsed() < COMMAND_MEMBERSHIP_TTL);
            if state.refreshed.is_some_and(|t| t.elapsed() >= COMMAND_MEMBERSHIP_TTL) {
                state.refreshed = None;
            }
            !(state.refresh.is_none() && state.departures.is_empty() && state.refreshed.is_none() && state.known.is_empty())
        });
    }

    async fn member_change(&self, guild: i64, discord_id: i64, name: Option<String>) -> Result<()> {
        let mut state = self.member_state(guild).lock_owned().await;
        if let Some(refresh) = state.refresh.as_mut() {
            refresh.changes.insert(discord_id, name.clone());
        }
        match name {
            Some(name) => {
                self.db().add_members(guild, &[(discord_id, name.clone())]).await?;
                state.known.insert(discord_id, name);
                Ok(())
            }
            None => {
                state.known.remove(&discord_id);
                state.departures.insert(discord_id, Instant::now());
                self.db().remove_member(guild, discord_id).await
            }
        }
    }

    pub(crate) async fn forget_member_cache(&self, discord_id: i64) {
        let cells: Vec<_> = self.members.lock().unwrap().values().cloned().collect();
        for cell in cells {
            cell.lock().await.known.remove(&discord_id);
        }
    }

    pub(crate) fn roster_ticket(&self, guild: i64) -> Option<u64> {
        self.roster_gate.lock().unwrap().ticket(guild)
    }

    pub(crate) async fn roster_read<T>(
        &self,
        guild: Option<i64>,
        query: impl std::future::Future<Output = Result<T>>,
    ) -> Result<Option<T>> {
        let Some(guild) = guild else { return query.await.map(Some) };
        let Some(ticket) = self.roster_ticket(guild) else { return Ok(None) };
        let value = query.await?;
        Ok((self.roster_ticket(guild) == Some(ticket)).then_some(value))
    }

    pub(crate) async fn current_member(&self, guild: i64, user: i32) -> Result<Option<bool>> {
        self.roster_read(Some(guild), self.db().is_member(guild, user)).await
    }

    fn member_state(&self, guild: i64) -> Arc<tokio::sync::Mutex<MemberState>> {
        self.members.lock().unwrap().entry(guild).or_default().clone()
    }

    pub(crate) async fn remember_member(&self, ctx: &Ctx, guild: i64) -> Result<()> {
        let mut state = self.member_state(guild).lock_owned().await;
        if self.guild_names.read().unwrap().contains_key(&guild)
            && state.accepts_command(ctx.discord_id, ctx.received)
            && state.known.get(&ctx.discord_id) != Some(&ctx.name)
        {
            self.db().add_members(guild, &[(ctx.discord_id, ctx.name.clone())]).await?;
            state.known.insert(ctx.discord_id, ctx.name.clone());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleanup_waits_for_distinct_shards_and_uses_latest_ready() {
        let mut gate = RosterGate::default();
        assert_eq!(gate.ready_snapshot(1, 2, HashSet::from([1])), None);
        assert_eq!(gate.ready_snapshot(1, 2, HashSet::from([2])), None);
        assert_eq!(gate.ready_snapshot(0, 2, HashSet::from([3])), Some(HashSet::from([2, 3])));
        assert_eq!(gate.ready_snapshot(0, 2, HashSet::from([4])), None);
        assert_eq!(gate.ready_snapshot(1, 2, HashSet::new()), Some(HashSet::from([4])));
        assert_eq!(gate.ready_snapshot(1, 2, HashSet::new()), None);
        assert_eq!(gate.ready_snapshot(0, 2, HashSet::new()), None);
        assert_eq!(gate.ready_snapshot(0, 2, HashSet::from([5])), None);
    }

    #[cfg(feature = "db-tests")]
    #[tokio::test]
    async fn servers_left_while_offline_are_found_by_their_hash() -> Result<()> {
        let url = crate::db::test_database_url();
        let db = crate::db::connect(&url, Arc::new(crate::crypto::test_crypto())).await?;
        let bot = crate::meta::tests::bot(db.clone(), crate::lb::Lb::new(String::new()));
        let (live, joined, left, left_member_only, rejoined) = (380, 381, 382, 383, 384);
        for guild in [live, joined, left, rejoined] {
            db.set_prefix(guild, "!").await?;
        }
        let user = db.upsert_user(91376, "left-while-offline", "tok").await?;
        db.add_members(left_member_only, &[(91376, "Member".into())]).await?;
        bot.guild_names.write().unwrap().insert(joined, "Joined after READY".into());
        // Other tests' servers are in the list too, so only these four are checked and forgotten.
        let (tx, departed) = bot.departed_guilds(&HashSet::from([live])).await?;
        assert_eq!([live, joined, left, left_member_only].map(|g| departed.contains(&db.1.id(g))), [false, false, true, true]);
        // A server with only old membership data rejoins and saves a new prefix during cleanup.
        db.set_prefix(left_member_only, "?").await?;
        // Updating an existing row conflicts with the snapshot. Other servers must still be cleaned.
        db.set_prefix(rejoined, "#").await?;
        let hashes = [left, left_member_only, rejoined].map(|guild| db.1.id(guild));
        assert_eq!(crate::db::Db::forget_departed(tx, hashes.to_vec()).await?, 2);
        assert_eq!(db.prefix(rejoined).await?.as_deref(), Some("#"));
        assert_eq!(db.prefix(left_member_only).await?.as_deref(), Some("?"));
        assert!(db.prefix(left).await?.is_none() && !db.is_member(left_member_only, user).await?);
        let now = Instant::now();
        assert!(bot.reconcile_ready(0, 1, HashSet::new(), now).is_none());
        assert!(db.prefix(live).await?.is_some(), "an empty READY must not wipe every server");
        let snapshot = bot.reconcile_ready(0, 1, HashSet::from([live]), now).unwrap();
        assert!(snapshot.contains(&joined), "queued cleanup must be excluded from the offline sweep");
        {
            let mut gate = bot.roster_gate.lock().unwrap();
            gate.schedule_recovery(joined, Repair::Join("Rejoined".into()), now + Duration::from_secs(1));
            assert_eq!(gate.next_repair(0, 1, &HashSet::new()), Some((joined, Repair::Join("Rejoined".into()), true)));
        }
        for guild in [live, joined, left_member_only, rejoined] {
            db.forget_guild(guild).await?;
        }
        db.delete_user(user).await?;
        Ok(())
    }

    #[test]
    fn overflow_coalesces_events_and_waits_for_queued_work() {
        use twilight_model::gateway::payload::incoming::GuildDelete;

        let mut gate = RosterGate::default();
        gate.mark_ready(42);
        gate.mark_ready(24);
        gate.enqueue(42, false);
        let unavailable = Event::GuildDelete(GuildDelete { id: Id::new(42), unavailable: Some(true) });
        gate.recover_event(42, &unavailable, Instant::now());
        let leave = Event::GuildDelete(GuildDelete { id: Id::new(42), unavailable: None });
        gate.recover_event(42, &leave, Instant::now());
        gate.mark_ready(42);
        assert_eq!(gate.ticket(42), None);
        assert!(gate.ticket(24).is_some());
        assert!(gate.next_repair(0, 1, &HashSet::new()).is_none());
        gate.complete(42);
        assert!(gate.next_repair(0, 1, &HashSet::from([42])).is_none());
        assert_eq!(gate.next_repair(0, 1, &HashSet::new()), Some((42, Repair::Leave, true)));
        assert_eq!(gate.ticket(42), None);
    }

    #[test]
    fn recovery_cleans_up_a_departed_installation_before_rejoining() {
        let mut gate = RosterGate::default();
        let now = Instant::now();
        gate.enqueue(42, true);
        gate.schedule_recovery(42, Repair::Leave, now - Duration::from_secs(1));
        gate.schedule_recovery(42, Repair::Join("New server".into()), now);
        // An older removal can still be in the worker queue.
        gate.schedule_recovery(42, Repair::Leave, now - Duration::from_secs(1));
        assert!(gate.next_repair(0, 1, &HashSet::new()).is_none());
        gate.complete(42);
        let expected = Repair::Join("New server".into());
        assert_eq!(gate.next_repair(0, 1, &HashSet::new()), Some((42, expected, true)));

        gate.retry(42, Repair::Join("New server".into()), true);
        gate.mark_ready(42);
        assert_eq!(gate.ticket(42), None);
        gate.repairs.get_mut(&42).unwrap().0 = now;
        assert_eq!(gate.next_repair(0, 1, &HashSet::new()), Some((42, Repair::Join("New server".into()), true)));
    }

    #[test]
    fn transient_failure_advances_the_repair_deadline() {
        let mut gate = RosterGate::default();
        gate.mark_ready(42);
        let original_deadline = Instant::now() + Duration::from_secs(120);
        gate.repairs.insert(42, (original_deadline, Repair::Refresh));
        gate.retry(42, Repair::Refresh, false);
        let (due, _) = gate.repairs.get_mut(&42).unwrap();
        assert!(*due < original_deadline);
        *due = Instant::now();
        assert_eq!(gate.ticket(42), None);
        assert_eq!(gate.next_repair(0, 1, &HashSet::new()), Some((42, Repair::Refresh, false)));
        gate.mark_ready(42);
        assert!(gate.ticket(42).is_some());
    }

    #[test]
    fn pending_roster_changes_block_reads_and_invalidate_old_tickets() {
        let mut gate = RosterGate::default();
        assert_eq!(gate.ticket(42), None);
        gate.mark_ready(42);
        gate.mark_ready(24);
        let old = gate.ticket(42).unwrap();
        gate.enqueue(42, false);
        assert_eq!(gate.ticket(42), None);
        assert!(gate.ticket(24).is_some());
        gate.complete(42);
        assert_ne!(gate.ticket(42).unwrap(), old);
        gate.enqueue(42, true);
        gate.complete(42);
        assert_eq!(gate.ticket(42), None);
    }

    #[test]
    fn refreshed_roster_rejects_delayed_membership_writes() {
        let mut state = MemberState::default();
        let received = Instant::now() - Duration::from_secs(1);
        state.refreshed = Some(Instant::now() - Duration::from_millis(500));
        assert!(!state.accepts_command(1, received));
        assert!(state.accepts_command(1, Instant::now()));
        let mut departed = MemberState::default();
        departed.departures.insert(1, Instant::now() - Duration::from_millis(500));
        assert!(!departed.accepts_command(1, received));
        assert!(departed.accepts_command(2, received));
    }

    #[test]
    fn roster_refresh_applies_changes_after_all_unique_chunks() {
        let mut refresh = MemberRefresh {
            nonce: "test".into(), started: Instant::now(), chunks: Default::default(),
            members: Default::default(), changes: Default::default(),
        };
        assert!(!refresh.complete(1, 2, [(10, "Departing".into())]));
        refresh.changes.insert(10, None);
        refresh.changes.insert(11, Some("Renamed".into()));
        assert!(!refresh.complete(1, 2, [(12, "Duplicate chunk".into())]));
        assert!(refresh.complete(0, 2, [(11, "Old name".into()), (13, "Present".into())]));
        assert_eq!(refresh.members, HashMap::from([(11, "Renamed".into()), (13, "Present".into())]));
    }

    #[test]
    fn roster_gate_stats_track_queue_coalesce_overflow_and_repairs() {
        let mut gate = RosterGate::default();
        gate.enqueue(1, false);
        gate.enqueue(1, false);
        gate.enqueue(2, false);
        gate.record_coalesced();
        gate.record_overflow();
        gate.complete(1);
        gate.repairs.insert(3, (Instant::now() - Duration::from_secs(1), Repair::Overflow));
        assert!(gate.next_repair(0, 1, &HashSet::new()).is_some());
        let stats = gate.stats();
        assert_eq!(stats["enqueued"], 3);
        assert_eq!(stats["pending_events"], 2);
        assert_eq!(stats["max_pending"], 3);
        assert_eq!(stats["coalesced"], 1);
        assert_eq!(stats["overflows"], 1);
        assert_eq!(stats["repairs_started"], 1);
    }
}
