use super::hash_idx;
use std::{hash::Hash, mem::replace};

const INIT_CAP: usize = 16;
const RESIZE_RATION: f64 = 0.5;

pub struct LinearMap<K, V> {
    arr: Vec<Option<(K, V)>>, // cycle probe
    len: usize,
}

impl<K: Eq + Hash, V> LinearMap<K, V> {
    pub fn new() -> Self {
        Self::with_cap(INIT_CAP)
    }

    pub fn with_cap(cap: usize) -> Self {
        let n = cap.max(INIT_CAP).next_power_of_two();
        Self {
            arr: (0..n).map(|_| None).collect(),
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn cap(&self) -> usize {
        self.arr.len()
    }

    pub fn get(&self, k: &K) -> Option<&V> {
        let mask = self.cap() - 1;
        let mut i = hash_idx(k, self.cap());
        while let Some((ik, iv)) = self.arr[i].as_ref() {
            if ik == k {
                return Some(iv);
            }
            i = (i + 1) & mask;
        }
        None
    }

    pub fn get_mut(&mut self, k: &K) -> Option<&mut V> {
        let mask = self.cap() - 1;
        let mut i = hash_idx(k, self.cap());
        while let Some((ik, _)) = self.arr[i].as_ref() {
            if ik == k {
                return self.arr[i].as_mut().map(|(_, v)| v);
            }
            i = (i + 1) & mask;
        }
        None
    }

    pub fn put(&mut self, k: K, v: V) -> Option<V> {
        self.check_resize();
        let mask = self.cap() - 1;
        let mut i = hash_idx(&k, self.cap());
        while let Some((ik, _)) = self.arr[i].as_ref() {
            if *ik == k {
                let (_, iv) = self.arr[i].as_mut().unwrap();
                return Some(replace(iv, v));
            }
            i = (i + 1) & mask;
        }
        self.arr[i] = Some((k, v));
        self.len += 1;
        None
    }

    pub fn remove(&mut self, k: &K) -> Option<V> {
        let cap = self.cap();
        let mask = cap - 1;
        let mut i = hash_idx(k, cap);
        while let Some((ik, _)) = self.arr[i].as_ref() {
            if ik == k {
                let mut hole = i;
                let (_, v) = self.arr[hole].take().unwrap();
                let mut j = (hole + 1) & mask;
                while let Some((jk, _)) = self.arr[j].as_ref() {
                    let h_j = hash_idx(jk, cap);
                    // when h_j -> hole -> j:
                    if (hole.wrapping_sub(h_j) & mask) < (j.wrapping_sub(h_j) & mask) {
                        self.arr.swap(hole, j);
                        hole = j;
                    }
                    j = (j + 1) & mask;
                }
                self.len -= 1;
                return Some(v);
            }
            i = (i + 1) & mask;
        }
        None
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.arr.iter().flatten().map(|(k, v)| (k, v))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.arr.iter_mut().flatten().map(|(k, v)| (&*k, v))
    }

    fn check_resize(&mut self) {
        if self.len as f64 <= (self.cap() as f64 * RESIZE_RATION) {
            return;
        }
        self.resize();
    }

    fn resize(&mut self) {
        let new_cap = self.cap() * 2;
        let mask = new_cap - 1;
        let old = replace(&mut self.arr, (0..new_cap).map(|_| None).collect());
        for (k, v) in old.into_iter().flatten() {
            let mut j = hash_idx(&k, new_cap);
            while self.arr[j].is_some() {
                j = (j + 1) & mask;
            }
            self.arr[j] = Some((k, v));
        }
    }
}

impl<K: Eq + Hash, V> super::Map<K, V> for LinearMap<K, V> {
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

impl<K: Eq + Hash, V> Default for LinearMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hashmap::test_util::{check_edge_cases, check_matches_hashmap};

    #[test]
    fn map_ops() {
        check_edge_cases(LinearMap::new());
        check_matches_hashmap(LinearMap::new());
    }
}
