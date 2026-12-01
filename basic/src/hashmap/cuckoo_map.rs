use std::{
    hash::{DefaultHasher, Hash, Hasher},
    mem::replace,
};

const INIT_CAP: usize = 8;
const RESIZE_RATION: f64 = 0.6;
const SEEDS: [usize; 2] = [123, 999];
const MAX_KICKS: usize = 32;

pub struct CuckooMap<K, V> {
    tables: [Vec<Option<(K, V)>>; 2],
    len: usize,
    cap: usize,
}

impl<K: Eq + Hash, V> CuckooMap<K, V> {
    pub fn with_cap(cap: usize) -> Self {
        let cap = cap.max(INIT_CAP).next_power_of_two();
        Self {
            tables: [0, 1].map(|_| (0..cap).map(|_| None).collect()),
            len: 0,
            cap,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn find(&self, k: &K) -> Option<(usize, usize)> {
        for i in 0..2 {
            let h = self.hash(i, k);
            if let Some((tk, _)) = &self.tables[i][h]
                && tk == k
            {
                return Some((i, h));
            }
        }
        None
    }

    pub fn get(&self, k: &K) -> Option<&V> {
        self.find(k)
            .and_then(|(i, h)| Some(&self.tables[i][h].as_ref()?.1))
    }

    pub fn get_mut(&mut self, k: &K) -> Option<&mut V> {
        self.find(k)
            .and_then(|(i, h)| Some(&mut self.tables[i][h].as_mut()?.1))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.tables
            .iter()
            .flat_map(|t| t.iter().flatten().map(|(k, v)| (k, v)))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.tables
            .iter_mut()
            .flat_map(|t| t.iter_mut().flatten().map(|(k, v)| (&*k, v)))
    }

    pub fn remove(&mut self, k: &K) -> Option<V> {
        self.find(k).and_then(|(i, h)| {
            let (_, v) = self.tables[i][h].take()?;
            self.len -= 1;
            Some(v)
        })
    }

    pub fn put(&mut self, k: K, v: V) -> Option<V> {
        if let Some(tv) = self.get_mut(&k) {
            return Some(replace(tv, v));
        }
        self.insert(k, v);
        None
    }

    fn insert(&mut self, mut k: K, mut v: V) {
        'retry: loop {
            let mut i = 0;
            for _ in 0..MAX_KICKS {
                let h = self.hash(i, &k);
                if self.tables[i][h].is_none() {
                    self.tables[i][h] = Some((k, v));
                    break 'retry;
                }
                (k, v) = self.tables[i][h].replace((k, v)).unwrap();
                i ^= 1;
            }

            self.resize();
        }
        self.len += 1;
        self.check_resize();
    }

    fn check_resize(&mut self) {
        if self.len as f64 <= (self.cap as f64 * RESIZE_RATION) {
            return;
        }
        self.resize();
    }

    fn resize(&mut self) {
        self.cap *= 2;
        let old = replace(
            &mut self.tables,
            [0, 1].map(|_| (0..self.cap).map(|_| None).collect()),
        );
        self.len = 0;

        for (k, v) in old.into_iter().flatten().flatten() {
            self.insert(k, v);
        }
    }

    fn hash(&self, i: usize, k: &K) -> usize {
        let mut h = DefaultHasher::new();
        SEEDS[i].hash(&mut h);
        k.hash(&mut h);
        h.finish() as usize & (self.cap - 1)
    }
}

impl<K: Eq + Hash, V> super::Map<K, V> for CuckooMap<K, V> {
    fn len(&self) -> usize {
        self.len()
    }
    fn get(&self, k: &K) -> Option<&V> {
        self.get(k)
    }
    fn get_mut(&mut self, k: &K) -> Option<&mut V> {
        self.get_mut(k)
    }
    fn put(&mut self, k: K, v: V) -> Option<V> {
        self.put(k, v)
    }
    fn remove(&mut self, k: &K) -> Option<V> {
        self.remove(k)
    }
    fn iter<'a>(&'a self) -> impl Iterator<Item = (&'a K, &'a V)>
    where
        K: 'a,
        V: 'a,
    {
        self.iter()
    }
    fn iter_mut<'a>(&'a mut self) -> impl Iterator<Item = (&'a K, &'a mut V)>
    where
        K: 'a,
        V: 'a,
    {
        self.iter_mut()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hashmap::test_util::{check_edge_cases, check_matches_hashmap};

    #[test]
    fn map_ops() {
        check_edge_cases(CuckooMap::with_cap(INIT_CAP));
        check_matches_hashmap(CuckooMap::with_cap(INIT_CAP));
    }
}
