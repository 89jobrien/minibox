//! UID/GID range allocation derived from the current user namespace.

use crate::Result;

/// Size of one container UID/GID range.
pub const UID_RANGE_SIZE: u32 = 65_536;
/// Historical shared range start, kept when the namespace can represent it.
const LEGACY_SHARED_START: u32 = 100_000;
/// Historical exclusive range start, kept when the namespace can represent it.
const LEGACY_EXCLUSIVE_START: u32 = 165_536;

/// UID/GID ranges allocatable from the ids the current user namespace can address.
///
/// When minibox runs nested inside another user-namespace-based runtime, the
/// enclosing namespace maps only a limited set of ids. Allocating outside that
/// set makes ordinary file creation fail with `EOVERFLOW` (issue #526), so the
/// pool is derived from `/proc/self/uid_map` instead of assumed.
#[derive(Debug)]
pub struct UidRangePool {
    exclusive_next: u32,
    exclusive_end: u32,
    shared_start: Option<u32>,
}

impl std::fmt::Display for UidRangePool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.shared_start {
            Some(shared) => write!(
                f,
                "exclusive {}..{}, shared {shared}",
                self.exclusive_next, self.exclusive_end
            ),
            None => write!(
                f,
                "exclusive {}..{}",
                self.exclusive_next, self.exclusive_end
            ),
        }
    }
}

impl UidRangePool {
    /// The historical fixed ranges, used when `/proc/self/uid_map` is unavailable.
    #[must_use]
    pub const fn legacy() -> Self {
        Self {
            exclusive_next: LEGACY_EXCLUSIVE_START,
            exclusive_end: u32::MAX,
            shared_start: Some(LEGACY_SHARED_START),
        }
    }

    /// Derive the pool from `/proc/self/uid_map` contents for effective UID `euid`.
    ///
    /// Only the *inside* ids of each map line are addressable from this
    /// namespace, so a 65,536-wide range must fit entirely inside one line.
    /// The historical ranges are kept when the namespace covers them; a
    /// constrained namespace gets whatever its selected segment offers instead
    /// of an unrepresentable range.
    ///
    /// # Errors
    ///
    /// Returns a message when no map line exposes a contiguous range large
    /// enough for one container.
    pub fn from_uid_map(contents: &str, euid: u32) -> std::result::Result<Self, String> {
        let mut segments: Vec<(u32, u32)> = contents
            .lines()
            .filter_map(|line| {
                let mut fields = line.split_whitespace();
                let inside = fields.next()?.parse::<u32>().ok()?;
                let _outside = fields.next()?;
                let length = fields.next()?.parse::<u32>().ok()?;
                Some((inside, length))
            })
            .filter(|(_, length)| *length >= UID_RANGE_SIZE)
            .collect();
        segments.sort_unstable();

        let (base, length) = segments
            .iter()
            .find(|(start, length)| *start <= euid && euid < start.saturating_add(*length))
            .or_else(|| segments.iter().max_by_key(|(_, length)| *length))
            .copied()
            .ok_or_else(|| {
                format!(
                    "current user namespace exposes no contiguous {UID_RANGE_SIZE}-id range \
                     (uid_map: {contents:?}); cannot allocate a container UID range"
                )
            })?;

        let end = base.saturating_add(length);
        if base <= LEGACY_SHARED_START
            && end >= LEGACY_EXCLUSIVE_START.saturating_add(UID_RANGE_SIZE)
        {
            return Ok(Self {
                exclusive_next: LEGACY_EXCLUSIVE_START,
                exclusive_end: end,
                shared_start: Some(LEGACY_SHARED_START),
            });
        }

        let room_for_shared = length >= 2 * UID_RANGE_SIZE;
        Ok(Self {
            exclusive_next: if room_for_shared {
                base + UID_RANGE_SIZE
            } else {
                base
            },
            exclusive_end: end,
            shared_start: room_for_shared.then_some(base),
        })
    }

    /// Reserve the next exclusive range.
    ///
    /// # Errors
    ///
    /// Returns an error when the representable pool is exhausted.
    pub fn allocate_exclusive(&mut self) -> Result<u32> {
        let end = self
            .exclusive_next
            .checked_add(UID_RANGE_SIZE)
            .ok_or_else(|| anyhow::anyhow!("exclusive UID range pool exhausted"))?;
        if end > self.exclusive_end {
            anyhow::bail!(
                "exclusive UID range pool exhausted: no {UID_RANGE_SIZE}-id range left below {}",
                self.exclusive_end
            );
        }
        let start = self.exclusive_next;
        self.exclusive_next = end;
        Ok(start)
    }

    /// Pick the shared range, or fall back to an exclusive range when the
    /// namespace is too small to reserve one for sharing.
    ///
    /// # Errors
    ///
    /// Returns an error when the representable pool is exhausted.
    pub fn allocate_shared(&mut self) -> Result<u32> {
        match self.shared_start {
            Some(start) => Ok(start),
            None => self.allocate_exclusive(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_pool_keeps_the_historical_ranges() {
        let mut pool = UidRangePool::legacy();
        assert_eq!(
            pool.allocate_shared().expect("shared range"),
            LEGACY_SHARED_START
        );
        assert_eq!(
            pool.allocate_exclusive().expect("exclusive range"),
            LEGACY_EXCLUSIVE_START
        );
    }

    #[test]
    fn initial_namespace_keeps_legacy_ranges_when_representable() {
        let mut pool = UidRangePool::from_uid_map("         0          0 4294967295\n", 0)
            .expect("initial namespace pool");
        assert_eq!(
            pool.allocate_shared().expect("shared range"),
            LEGACY_SHARED_START
        );
        assert_eq!(
            pool.allocate_exclusive().expect("exclusive range"),
            LEGACY_EXCLUSIVE_START
        );
    }

    /// #526: nested under a runtime that only exposes 65,536 ids, the pool must
    /// stay inside that segment instead of handing out an unrepresentable range.
    #[test]
    fn constrained_nested_namespace_stays_inside_its_segment() {
        let mut pool = UidRangePool::from_uid_map("0 0 65536\n", 0).expect("nested pool");
        assert_eq!(pool.allocate_exclusive().expect("first range"), 0);
        assert!(
            pool.allocate_exclusive().is_err(),
            "a second range cannot fit in a 65,536-id namespace"
        );
    }

    #[test]
    fn larger_segment_reserves_shared_before_exclusive() {
        let mut pool = UidRangePool::from_uid_map("1000 0 200000\n", 1000).expect("pool");
        assert_eq!(pool.allocate_shared().expect("shared range"), 1000);
        assert_eq!(
            pool.allocate_exclusive().expect("exclusive range"),
            1000 + UID_RANGE_SIZE
        );
    }

    #[test]
    fn namespace_smaller_than_one_range_is_rejected() {
        let error = UidRangePool::from_uid_map("0 0 32768\n", 0).expect_err("too small");
        assert!(error.contains("65536"), "got: {error}");
    }
}
