use std::cell::RefCell;
use std::collections::{BinaryHeap, HashMap};
use std::sync::Mutex;

thread_local! {
    static WAITING: RefCell<HashMap<u32, u8>> = RefCell::default();
}

static BEDS: Mutex<Option<HashMap<u32, String>>> = Mutex::new(None);

pub fn arrive(patient: u32, urgency: u8) {
    WAITING.with_borrow_mut(|waiting| waiting.insert(patient, urgency));
}

pub fn in_order() -> Vec<(u8, u32)> {
    let heap: BinaryHeap<(u8, u32)> =
        WAITING.with_borrow(|waiting| waiting.iter().map(|(id, urgency)| (*urgency, *id)).collect());
    heap.into_sorted_vec()
}

pub fn occupied() -> usize {
    BEDS.lock().unwrap().iter().flat_map(|beds| beds.values()).filter(|name| !name.is_empty()).count()
}

pub fn lowest() -> Option<u32> {
    WAITING.with_borrow(|waiting| waiting.keys().min().copied())
}

pub fn urgent() -> Option<u8> {
    let mut highest = None;
    WAITING.with_borrow(|waiting| {
        for urgency in waiting.values() {
            highest = highest.max(Some(*urgency));
        }
    });
    highest
}
