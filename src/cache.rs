use std::{
    collections::BTreeMap,
    io::Error,
    sync::{LazyLock, RwLock},
    time::{Duration, Instant},
};
use tracing::{error, trace};
use uuid::Uuid;

static THING_STATUS_CACHE: LazyLock<RwLock<BTreeMap<Uuid, Instant>>> =
    LazyLock::new(|| RwLock::new(Default::default()));

const DEFAULT_CACHE_TIMEOUT: Duration = Duration::from_secs(2);

pub fn has_expired_for(id: &Uuid) -> Result<bool, Error> {
    trace!("has_expired_for => checking if the cache timeout for {id} has expired");
    let cache = THING_STATUS_CACHE.read().unwrap();
    if let Some(expiration) = cache.get(id) {
        let now = Instant::now();
        Ok(now > *expiration)
    } else {
        error!("has_expired_for => weird, {id} is not in the cache...");
        Err(Error::new(
            std::io::ErrorKind::InvalidInput,
            "UUID not found in cache",
        ))
    }
}

pub fn set_for(id: Uuid) -> Result<(), Error> {
    trace!("set_for => setting cache timeout of {DEFAULT_CACHE_TIMEOUT:?} for {id}");
    let cache_lock = &mut THING_STATUS_CACHE.write().unwrap();
    cache_lock.insert(id, Instant::now() + DEFAULT_CACHE_TIMEOUT);
    Ok(())
}

pub fn remove_for(id: &Uuid) -> Result<(), Error> {
    trace!("set_for => removing cache timeout for {id}");
    let cache_lock = &mut THING_STATUS_CACHE.write().unwrap();
    cache_lock.remove(id);
    Ok(())
}
