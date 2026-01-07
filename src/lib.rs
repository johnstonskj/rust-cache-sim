use crate::server::{ThingObject, ThingRequest};
use std::io::Error;
use tracing::{info, trace};
use uuid::Uuid;

///
/// This function will create a `ThingObject` associated with the provided `id`.
///
/// The creation process is async, so the server returns no data. To prevent fast
/// polling loops we add an entry in a cache with a reasonable timeout.
///
pub fn make_a_thing(id: Uuid) -> Result<(), Error> {
    info!("make_a_thing => make a new ThingObject for the id {id}");
    let request = ThingRequest::default();
    match server::post(id, request) {
        Ok(_) => {
            trace!("make_a_thing => server returned success, so adding an entry to the cache");
            cache::set_for(id)
        }
        Err(e) => Err(e),
    }
}

///
/// This implements the cache-aware fetch.
///
pub fn get_a_thing(id: &Uuid) -> Result<Option<ThingObject>, Error> {
    info!("get_a_thing => fetch ThingObject associated with id {id}");
    if cache::has_expired_for(id)? {
        let thing = server::get(*id)?;
        if thing.is_empty() {
            trace!("get_a_thing => server returned an empty thing, reset cache.");
            cache::set_for(*id)?;
            Ok(None)
        } else {
            trace!("get_a_thing => server returned goodness, clear cache");
            cache::remove_for(id)?;
            Ok(Some(thing))
        }
    } else {
        trace!("get_a_thing => cache has not timed out, so return None");
        Ok(None)
    }
}

pub mod cache;
pub mod logging;
pub mod retry;
pub mod server;
pub mod state;
