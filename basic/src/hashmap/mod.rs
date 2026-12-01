use std::hash::{DefaultHasher, Hash, Hasher};

pub mod cuckoo_map;
pub mod linear_map;
pub mod linked_map;

pub trait Map<K, V> {
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn get(&self, k: &K) -> Option<&V>;
    fn get_mut(&mut self, k: &K) -> Option<&mut V>;
    fn put(&mut self, k: K, v: V) -> Option<V>;
    fn remove(&mut self, k: &K) -> Option<V>;
    fn iter<'a>(&'a self) -> impl Iterator<Item = (&'a K, &'a V)>
    where
        K: 'a,
        V: 'a;
    fn iter_mut<'a>(&'a mut self) -> impl Iterator<Item = (&'a K, &'a mut V)>
    where
        K: 'a,
        V: 'a;
}

pub(crate) fn hash<K: Hash>(k: &K) -> usize {
    let mut h = DefaultHasher::new();
    k.hash(&mut h);
    h.finish() as usize
}

pub(crate) fn hash_idx<K: Hash>(k: &K, cap: usize) -> usize {
    debug_assert!(cap.is_power_of_two());
    hash(k) & (cap - 1)
}

#[cfg(test)]
pub(crate) mod test_util {
    use std::collections::HashMap;

    use super::Map;

    pub fn check_edge_cases<M: Map<i32, &'static str>>(mut m: M) {
        assert!(m.is_empty());
        assert_eq!(None, m.get(&1));
        assert_eq!(None, m.get_mut(&1));
        assert_eq!(None, m.remove(&1));

        assert_eq!(None, m.put(1, "a"));
        assert_eq!(Some("a"), m.put(1, "b"));
        assert_eq!(Some(&"b"), m.get(&1));
        *m.get_mut(&1).unwrap() = "c";
        assert_eq!(Some("c"), m.remove(&1));
        assert!(m.is_empty());
    }

    pub fn check_matches_hashmap<M: Map<i32, i32>>(mut m: M) {
        let mut hm = HashMap::new();
        let mut seed = 1u64;
        for _ in 0..300 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let op = (seed >> 32) % 4;
            let k = ((seed >> 16) % 32) as i32;
            let v = (seed % 1000) as i32;
            match op {
                0 => assert_eq!(hm.insert(k, v), m.put(k, v)),
                1 => assert_eq!(hm.remove(&k), m.remove(&k)),
                2 => assert_eq!(hm.get(&k), m.get(&k)),
                _ => {
                    assert_eq!(hm.get_mut(&k), m.get_mut(&k));
                    if let (Some(a), Some(b)) = (hm.get_mut(&k), m.get_mut(&k)) {
                        *a += 1;
                        *b += 1;
                    }
                }
            }
            assert_eq!(hm.len(), m.len());
        }
        for k in 0..32 {
            assert_eq!(hm.get(&k), m.get(&k));
        }
        let got: HashMap<i32, i32> = m.iter().map(|(&k, &v)| (k, v)).collect();
        assert_eq!(hm, got);

        for (_, v) in m.iter_mut() {
            *v += 1;
        }
        for v in hm.values_mut() {
            *v += 1;
        }
        let got: HashMap<i32, i32> = m.iter().map(|(&k, &v)| (k, v)).collect();
        assert_eq!(hm, got);
    }
}
