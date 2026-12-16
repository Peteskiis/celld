use celld_logic::log_evict::{EvictionPolicy, FollowerHealth, Verdict};

#[test]
fn stalled_follower_needs_a_new_lease_after_reconfiguration() {
    let policy = EvictionPolicy::default();
    let mut health = FollowerHealth::default();
    let now = policy.backstop_ms;
    health.append_started("a", 0);
    assert_eq!(health.verdict(&policy, "a", &[], now), Verdict::Evict);
    health.evicted(&policy, "a", now);
    health.reset();
    assert!(!health.can_recruit("a", 9000, now));
    assert!(health.can_recruit("b", 9000, now));
    assert!(!health.can_recruit("a", 9000, now + 1));
    assert!(!health.can_recruit("a", 8000, now + 2));
    assert!(health.can_recruit("a", 10000, now + 3));
    assert!(health.can_recruit("a", 10000, now + 4));
}

#[test]
fn completed_append_and_protocol_rejection_keep_their_own_policies() {
    let policy = EvictionPolicy::default();
    let mut health = FollowerHealth::default();
    health.append_started("a", 0);
    health.append_completed("a", 100, 100);
    health.evicted(&policy, "a", 2000);
    assert!(health.can_recruit("a", 9000, 2000));
    health.append_incapable(&policy, "a", 2000);
    assert!(!health.can_recruit("a", 10000, 2001));
    assert!(health.can_recruit("a", 400000, 2000 + policy.quarantine_ms));
}
