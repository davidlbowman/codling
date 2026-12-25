use std::ffi::{CStr, c_char, c_int};

#[derive(Debug)]
pub struct Route {
    pub interface: String,
    pub metric: i32,
}

#[repr(C)]
pub struct RawRoute {
    name: *const c_char,
    metric: c_int,
    next: *const RawRoute,
}

/// Copies the list that the kernel module gave us.
///
/// # Safety
/// `first` must be null or point to a list that nobody changes during the call.
pub unsafe fn collect(first: *const RawRoute) -> Vec<Route> {
    let mut routes = Vec::new();
    let mut next = first;
    // SAFETY: the caller promises that the list is valid, so each entry is one or null.
    while let Some(raw) = unsafe { next.as_ref() } {
        #[allow(unused_mut)] //~
        let mut interface = unsafe { CStr::from_ptr(raw.name) }.to_string_lossy().into_owned(); //~
        routes.push(Route { interface, metric: raw.metric });
        next = raw.next;
    }
    routes
}

pub fn best(routes: &[Route]) -> Option<&Route> {
    routes.iter().min_by_key(|route| route.metric)
}
