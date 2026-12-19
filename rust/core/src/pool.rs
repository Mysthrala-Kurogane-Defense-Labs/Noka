#![forbid(unsafe_code)]
use crate::{Result, Session, events::Gate};
use std::collections::BTreeMap;

/// Identity supplied by authenticated middleware, never by a wire frame.
#[derive(Clone, Eq, PartialEq, Ord, PartialOrd)]
pub struct Identity {
    pub principal: String,
    pub tenant: String,
    pub session: String,
    pub view: String,
}
#[derive(Default)]
pub struct Owner {
    pub model: Session,
    pub events: Gate,
    touched: u64,
}
/// Serialized admission with monotonic seconds supplied by the host.
pub struct Pool {
    owners: BTreeMap<Identity, Owner>,
    capacity: usize,
    timeout: u64,
    clock: u64,
}
impl Pool {
    #[must_use]
    pub fn new(capacity: usize, timeout: u64) -> Self {
        Self {
            owners: BTreeMap::new(),
            capacity,
            timeout,
            clock: 0,
        }
    }
    /// Drop expired sessions even when no new sessions arrive.
    pub fn expire(&mut self, now: u64) {
        self.clock = self.clock.max(now);
        self.owners
            .retain(|_, o| self.clock - o.touched < self.timeout);
    }
    /// Open only after fresh authentication. Never silently revive expired writes.
    /// # Errors
    /// Rejects unbound identities, stale clocks, and capacity exhaustion.
    pub fn open(&mut self, key: Identity, now: u64) -> Result<&mut Owner> {
        if self.timeout == 0
            || self.clock > now
            || !crate::valid(&key.view)
            || [&key.tenant, &key.principal, &key.session]
                .iter()
                .any(|s| s.is_empty() || s.len() > 256)
        {
            return Err("E_DENIED");
        }
        self.expire(now);
        if self.owners.len() >= self.capacity && !self.owners.contains_key(&key) {
            return Err("E_LIMIT");
        }
        let owner = self.owners.entry(key).or_default();
        owner.touched = now;
        Ok(owner)
    }
    /// Look up a live, already authenticated binding.
    /// # Errors
    /// Expired, unknown and mismatched identities require reauthentication.
    pub fn resume(&mut self, key: &Identity, now: u64) -> Result<&mut Owner> {
        if now < self.clock {
            return Err("E_DENIED");
        }
        self.expire(now);
        let owner = self.owners.get_mut(key).ok_or("E_DENIED")?;
        owner.touched = now;
        Ok(owner)
    }
    pub fn revoke(&mut self, key: &Identity) {
        self.owners.remove(key);
    }
}
#[cfg(test)]
mod tests {
    use super::{Identity, Pool};
    #[test]
    fn admission_and_expiry() {
        let alice = Identity {
            principal: "alice".into(),
            tenant: "a".into(),
            session: "one".into(),
            view: "review".into(),
        };
        let bob = Identity {
            tenant: "b".into(),
            ..alice.clone()
        };
        let mut pool = Pool::new(1, 30);
        pool.open(alice.clone(), 1).unwrap();
        assert!(matches!(pool.open(bob.clone(), 2), Err("E_LIMIT")));
        assert!(matches!(pool.resume(&bob, 2), Err("E_DENIED")));
        assert!(matches!(pool.resume(&alice, 31), Err("E_DENIED")));
        pool.open(bob.clone(), 31).unwrap();
        pool.revoke(&bob);
        assert!(pool.resume(&bob, 32).is_err());
    }
}
