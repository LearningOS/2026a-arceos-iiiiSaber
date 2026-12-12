pub use alloc::collections::*;

use alloc::{boxed::Box, string::String, vec, vec::Vec};

struct Node {
    key: String,
    value: u32,
    next: Option<Box<Node>>
}

struct Bucket {
    head : Box<Node>
}

impl Bucket {
    fn new() ->Self{
        Self {
            head: Box::new(Node {
                key: String::new(),
                value: 0,
                next: None,
            })
        }
    }
}

pub struct HashMap {
    buckets: alloc::vec::Vec<Bucket>,
    bucket_count: usize,
}


struct PairIter<'a> {
    remaining: &'a [(String, u32)],
}

impl<'a> Iterator for PairIter<'a > {
    type Item = (&'a String, &'a u32);

    fn next(&mut self) -> Option<Self::Item> {
        let (entry, rest) = self.remaining.split_first()?;
        self.remaining = rest;
        Some((&entry.0, &entry.1))
    }
}

impl HashMap {
    pub fn new() -> Self {
        Self {
            buckets: (0..16).map(|_| Bucket::new()).collect(),
            bucket_count: 0,
        }
    }

    fn hash(key: &String, capacity: usize) -> usize {
        let mut ret = 0;
        for ch in key.bytes() {
            ret = (ret + ch as usize) % capacity;
        }
        ret
    }

    pub fn iter(&self,) -> impl Iterator<Item = (&String, &u32)> + '_{
        let mut v:Vec<(&String, &u32)> = vec![];
        for bucket in &self.buckets {
            if let Some(mut p) = &bucket.head.next.as_deref() {
                v.push((&p.key, &p.value));
                while let Some(node) = p.next.as_deref() {
                    v.push((&node.key, &node.value));
                    p = node;
                }
            } else {
                continue;
            }
        }

        return v.into_iter();
    }

    fn check_rehash(&mut self, key: &String) {
        let idx = Self::hash(&key, self.buckets.len());
        let mut p = &self.buckets[idx].head;
        if p.next.is_none() {
            self.bucket_count += 1;

            if self.bucket_count as f64 / self.buckets.len() as f64 > 0.75 {

                let capacity = self.buckets.len() * 2;
                let mut new_buckets = (0..capacity).map(|_| Bucket::new()).collect();
                
                // move to new buckets
                for (k, v) in self.iter() {
                    Self::raw_insert(&mut new_buckets, k.clone(), *v);
                };
                
                self.bucket_count = 0;

                for bucket in &new_buckets {
                    if bucket.head.next.is_some() {
                        self.bucket_count += 1;
                    }
                }
                self.buckets = new_buckets;
            }
        };
    }

    pub fn insert(&mut self, key: String, value: u32) {
        self.check_rehash(&key);
        Self::raw_insert(&mut self.buckets, key, value);
    }

    fn raw_insert(buckets:&mut alloc::vec::Vec<Bucket>, key: String, value: u32) {
        let idx = Self::hash(&key, buckets.len());
        let cur: Node = Node {
            key,
            value,
            next: None,
        };
        let mut p:&mut Node  = buckets[idx].head.as_mut();
        while p.next.is_some() {
            let node = p.next.as_deref_mut().unwrap();
            if node.key == cur.key {
                node.value = value;
                return;
            }
            p = node;
        }
        p.next = Some(Box::new(cur));
    }


}
