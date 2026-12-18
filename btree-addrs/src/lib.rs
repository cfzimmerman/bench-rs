use std::collections::BTreeMap;
use std::net::Ipv6Addr;

use rand::Rng;
use rand::RngExt;

/// A test sample.
///
/// Use case: I have a collection of IP addresses and
/// frequently need to iterate a stable subset of them.
///
/// It's simpler to iterate all addresses and filter during runtime,
/// but it's algorithmically more efficient to build and maintain an
/// index for the exact subset.
///
/// For an input of N elements with an index size of (N * selectivity),
/// how does index performance scale relative to a filtered map?
///
/// This sample contains both an index map and the map of all addresses
/// from which it was derived.
pub struct Sample {
    pub all: BTreeMap<Ipv6Addr, bool>,
    /// A subset of `all`. Values are meaningless and only exist for
    /// consistent memory usage.
    pub index: BTreeMap<Ipv6Addr, bool>,
}

impl Sample {
    pub fn new(mut rng: impl Rng, size: usize, selectivity: f64) -> Self {
        let mut all = BTreeMap::new();
        let mut index = BTreeMap::new();

        for _ in 0..size {
            let addr = Ipv6Addr::from_bits(rng.random::<u128>());

            let select = rng.random_bool(selectivity);
            if select {
                index.insert(addr, true);
            }
            all.insert(addr, select);
        }

        Self { all, index }
    }

    /// Returns from the `all` set those entries where the value is true.
    pub fn iter_all(&self) -> impl Iterator<Item = Ipv6Addr> {
        self.all
            .iter()
            .filter_map(|(addr, val)| val.then_some(*addr))
    }

    /// Returns all keys in the index set.
    ///
    /// This intentionally uses `filter_map` to prevent size hint
    /// optimization. The motivating case filters on other value parameters
    /// that make it irrelevant.
    pub fn iter_index(&self) -> impl Iterator<Item = Ipv6Addr> {
        self.index
            .iter()
            .filter_map(|(addr, val)| val.then_some(*addr))
    }
}
