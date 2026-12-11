//! Send first, enrich later (like botgek's `spawn_enrichment`): a quick pass waits only `FAST_WAIT` for the
//! listen refresh and art lookups, the card goes out with what is ready, and the reply is edited once the
//! cut-short work has finished and the command, rerun, draws a different card.

use std::{future::Future, pin::Pin, sync::{Arc, Mutex}, time::Duration};

/// How long a quick pass waits for work that can finish after the card is sent.
pub(crate) const FAST_WAIT: Duration = Duration::from_millis(800);
/// The longest the enrichment waits for that work before giving up on the edit.
pub(crate) const ENRICH_LIMIT: Duration = Duration::from_secs(20);

/// Work the card was sent without; true when finishing it may have changed the card.
pub(crate) type Pending = Pin<Box<dyn Future<Output = bool> + Send>>;

tokio::task_local! {
    static PENDING: Arc<Mutex<Vec<Pending>>>;
}

/// `full`, or at most `quick` inside a quick pass.
pub(crate) fn quick_wait(full: Duration, quick: Duration) -> Duration {
    PENDING.try_with(|_| full.min(quick)).unwrap_or(full)
}

/// Inside a quick pass, records work the card was sent without; elsewhere does nothing.
pub(crate) fn defer(work: impl Future<Output = bool> + Send + 'static) {
    let _ = PENDING.try_with(|p| p.lock().unwrap().push(Box::pin(work)));
}

/// Runs `f` as a quick pass and returns its result with the work it cut short.
pub(crate) async fn quick<T>(f: impl Future<Output = T>) -> (T, Vec<Pending>) {
    let pending = Arc::new(Mutex::new(Vec::new()));
    let out = PENDING.scope(pending.clone(), f).await;
    let cut = std::mem::take(&mut *pending.lock().unwrap());
    (out, cut)
}

/// Waits for the cut-short work, up to `ENRICH_LIMIT`: true when it all finished and some of it may have
/// changed the card, so the command is worth running again.
pub(crate) async fn settle(pending: Vec<Pending>) -> bool {
    tokio::time::timeout(ENRICH_LIMIT, futures_util::future::join_all(pending)).await.is_ok_and(|done| done.contains(&true))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn quick_pass_shortens_waits_and_collects_deferred_work() {
        assert_eq!(quick_wait(Duration::from_secs(3), FAST_WAIT), Duration::from_secs(3), "outside a quick pass nothing changes");
        defer(async { true }); // ignored outside a pass
        let ((w, none), cut) = quick(async {
            defer(async { true });
            (quick_wait(Duration::from_secs(3), FAST_WAIT), quick_wait(Duration::from_secs(2), Duration::ZERO))
        })
        .await;
        assert_eq!(w, FAST_WAIT);
        assert_eq!(none, Duration::ZERO);
        assert_eq!(cut.len(), 1);
        assert!(settle(cut).await);
        let (_, none) = quick(async {}).await;
        assert!(none.is_empty());
        let (_, unchanged) = quick(async { defer(async { false }) }).await;
        assert!(!settle(unchanged).await, "work that changed nothing must not rerun the command");
    }
}
