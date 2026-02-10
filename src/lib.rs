use std::any::TypeId;

use foldhash::fast::FixedState;

/// A Foldhash Hashmap with a fixed internal state.
pub type FixedHashMap<K, V> = std::collections::HashMap<K, V, FixedHasher>;

pub type FixedHashSet<K> = std::collections::HashSet<K, FixedHasher>;

/// A hashmap for keys that are pre-hashed, such as with `getrandom::u64()` or TypeId::of::<T>().
pub type NoHashMap<K, V> = std::collections::HashMap<K, V, std::hash::BuildHasherDefault<NoHasher>>;

/// A hashmap for TypeIds to some value V. TypeIds are pre-hashed, so you don't have to put them through a hasher.
pub type TypeIdMap<V> = NoHashMap<TypeId, V>;

/// A hasher that just passes the inner value on. Used for pre-hashed values.
#[derive(Default)]
pub struct NoHasher(u64);

impl std::hash::Hasher for NoHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        // prefer write_u64
        self.0 = bytes.iter().fold(self.0, |hash, b| {
            hash.rotate_left(8).wrapping_add(*b as u64)
        });
    }

    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.0 = i;
    }
}

const FIXED_HASHER: FixedState =
    FixedState::with_seed(0b1001010111101110000001001100010000000011001001101011001001111000);

/// Deterministic hasher based upon a random but fixed state.
#[derive(Copy, Clone, Default, Debug)]
pub struct FixedHasher;
impl std::hash::BuildHasher for FixedHasher {
    type Hasher = foldhash::fast::FoldHasher<'static>;

    #[inline]
    fn build_hasher(&self) -> Self::Hasher {
        FIXED_HASHER.build_hasher()
    }
}
