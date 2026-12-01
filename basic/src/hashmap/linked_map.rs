use super::hash_idx;
use std::{
    hash::Hash,
    iter::{from_fn, successors},
    mem::replace,
};

const INIT_CAP: usize = 8;
const RESIZE_RATION: f64 = 0.8;

pub struct LinkedMap<K, V> {
    buckets: Vec<Link<K, V>>,
    len: usize,
}

type Link<K, V> = Option<Box<Node<K, V>>>;

struct Node<K, V> {
    k: K,
    v: V,
    nxt: Link<K, V>,
}

impl<K: Eq + Hash, V> LinkedMap<K, V> {
    pub fn new() -> Self {
        Self::with_cap(INIT_CAP)
    }

    pub fn with_cap(cap: usize) -> Self {
        let buckets = (0..cap.max(INIT_CAP).next_power_of_two())
            .map(|_| None)
            .collect();
        Self { buckets, len: 0 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn get(&self, k: &K) -> Option<&V> {
        let b: usize = self.bucket_i(k);
        let mut p = &self.buckets[b];
        while let Some(node) = p
            && node.k != *k
        {
            p = &node.nxt;
        }
        p.as_ref().map(|n| &n.v)
    }

    pub fn get_mut(&mut self, k: &K) -> Option<&mut V> {
        self.get_node(k).map(|n| &mut n.v)
    }

    pub fn remove(&mut self, k: &K) -> Option<V> {
        let p = self.get_pre(k);
        let mut node = p.take()?;
        *p = node.nxt.take();
        self.len -= 1;
        Some(node.v)
    }

    pub fn put(&mut self, k: K, v: V) -> Option<V> {
        if let Some(node) = self.get_node(&k) {
            return Some(replace(&mut node.v, v));
        }
        // insert to head
        let b: usize = self.bucket_i(&k);
        let head = &mut self.buckets[b];
        let node = Node {
            k,
            v,
            nxt: head.take(),
        };
        head.replace(Box::new(node));
        self.len += 1;

        self.check_resize();
        None
    }

    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.buckets
            .iter()
            .flat_map(|b| successors(b.as_deref(), |n| n.nxt.as_deref()))
            .map(|n| (&n.k, &n.v))
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        let mut buckets = self.buckets.iter_mut();
        let mut p: Option<&mut Node<K, V>> = None;
        from_fn(move || {
            while p.is_none() {
                p = buckets.next()?.as_deref_mut();
            }
            let node = p.take()?;
            p = node.nxt.as_deref_mut();
            Some((&node.k, &mut node.v))
        })
    }

    fn get_node(&mut self, k: &K) -> Option<&mut Node<K, V>> {
        self.get_pre(k).as_mut().map(|b| &mut **b)
    }

    // till none or ==k
    fn get_pre(&mut self, k: &K) -> &mut Link<K, V> {
        let b: usize = self.bucket_i(k);
        let mut p = &mut self.buckets[b];
        while p.as_ref().is_some_and(|n| n.k != *k) {
            p = &mut p.as_mut().unwrap().nxt;
        }
        p
    }

    fn check_resize(&mut self) {
        let b = self.buckets.len();
        if self.len as f64 <= (b as f64 * RESIZE_RATION) {
            return;
        }

        let mut new: Vec<Link<K, V>> = (0..b * 2).map(|_| None).collect();
        for head in &mut self.buckets {
            let mut p = head.take();
            while let Some(mut node) = p {
                p = node.nxt.take();
                let b = hash_idx(&node.k, new.len());
                node.nxt = new[b].take();
                new[b] = Some(node);
            }
        }
        self.buckets = new;
    }

    fn bucket_i(&self, k: &K) -> usize {
        hash_idx(k, self.buckets.len())
    }
}

impl<K: Eq + Hash, V> super::Map<K, V> for LinkedMap<K, V> {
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

impl<K: Eq + Hash, V> Default for LinkedMap<K, V> {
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
        check_edge_cases(LinkedMap::new());
        check_matches_hashmap(LinkedMap::new());
    }
}
