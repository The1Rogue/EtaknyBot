
use crate::ply::Ply;

const ORDER: usize = 20;
const TT_SIZE: usize = 1 << ORDER; //13 MiB (1 * size_of::<Entry>())
const HASH_MASK: u64 = (1 << ORDER) - 1;


#[derive(Copy, Clone)]
pub struct Entry { //8 + 4 + 1 = 13 bytes
    hash: u64,
    ply: Ply,
    eval: i8, //TODO eval score type?
}

pub struct TTable {
    data: [Entry; TT_SIZE]
}


impl TTable {
    fn init() -> TTable {
        TTable {
            data: [Entry{hash: 0, ply: Ply::null(), eval: 0}; TT_SIZE]
        }
    }

    fn get(&self, hash: u64) -> Option<Entry> {
        let entry = self.data[(hash & HASH_MASK) as usize];
        if entry.hash == hash {
            return Some(entry);
        }
        None
    }

    fn put(&mut self, entry: Entry) {
        self.data[(entry.hash & HASH_MASK) as usize] = entry;
    }
}