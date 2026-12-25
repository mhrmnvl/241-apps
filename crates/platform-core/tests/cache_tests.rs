use std::sync::Arc;
use std::time::Duration;

use platform_core::cache::TtlCache;

const LONG: Duration = Duration::from_secs(60);

#[tokio::test]
async fn entries_expire_after_the_ttl() {
    let cache = TtlCache::new(Duration::from_millis(20), 4);
    cache.insert(1, "a").await;
    assert_eq!(cache.get(&1).await, Some("a"));
    tokio::time::sleep(Duration::from_millis(40)).await;
    assert_eq!(cache.get(&1).await, None);
}

#[tokio::test]
async fn capacity_evicts_the_entry_closest_to_expiry() {
    let cache = TtlCache::new(LONG, 2);
    cache.insert_many(vec![(1, "a"), (2, "b")]).await;
    cache.insert(2, "b2").await;
    assert_eq!(cache.get(&1).await, Some("a"));
    assert_eq!(cache.get(&2).await, Some("b2"));
    cache.insert(3, "c").await;
    assert_eq!(cache.get(&1).await, None);
    assert_eq!(cache.get(&3).await, Some("c"));
}

#[tokio::test]
async fn zero_ttl_or_size_stores_nothing() {
    for cache in [TtlCache::new(Duration::ZERO, 4), TtlCache::new(LONG, 0)] {
        cache.insert(1, "a").await;
        cache.insert_many(vec![(2, "b")]).await;
        assert_eq!(cache.get(&1).await, None);
        assert_eq!(cache.get_many(&[2, 1, 2]).await.1, vec![2, 1]);
    }
}

#[tokio::test]
async fn get_many_returns_misses_once_in_input_order() {
    let cache = TtlCache::new(LONG, 4);
    cache.insert(2, "b").await;
    let (hits, missing) = cache.get_many(&[3, 2, 1, 3]).await;
    assert_eq!(hits.get(&2), Some(&"b"));
    assert_eq!(missing, vec![3, 1]);
}

#[tokio::test]
async fn invalidate_and_clear_remove_entries() {
    let cache = TtlCache::new(Duration::MAX, 4);
    cache.insert(1, "a").await;
    assert_eq!(cache.get(&1).await, None);
    let cache = TtlCache::new(LONG, 4);
    cache.insert_many(vec![(1, "a"), (2, "b")]).await;
    cache.invalidate(&1).await;
    assert_eq!(cache.get(&1).await, None);
    cache.clear().await;
    assert_eq!(cache.get(&2).await, None);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn parallel_inserts_stay_within_the_limit() {
    let cache = Arc::new(TtlCache::new(LONG, 10));
    let tasks: Vec<_> = (0..50)
        .map(|key| {
            let cache = Arc::clone(&cache);
            tokio::spawn(async move { cache.insert(key, key).await })
        })
        .collect();
    for task in tasks {
        assert!(task.await.is_ok());
    }
    let keys: Vec<i32> = (0..50).collect();
    assert_eq!(cache.get_many(&keys).await.0.len(), 10);
}

#[tokio::test]
async fn a_fetched_answer_is_kept_and_a_failure_is_not() {
    let cache = TtlCache::new(LONG, 4);
    let failed: Result<i32, &str> = cache.get_or_fetch("key", async { Err("down") }).await;
    assert_eq!(failed, Err("down"));
    for answer in [1, 2] {
        let found: Result<i32, &str> = cache.get_or_fetch("key", async { Ok(answer) }).await;
        assert_eq!(found, Ok(1));
    }
}
