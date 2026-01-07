use cache_sim::{
    get_a_thing, logging, make_a_thing,
    retry::{FixedRetryCountPolicy, RetryWithDelayPolicy, RandomDurationPolicy, RetryPolicy as _,},
    server::ThingObject,
};
use std::{io::Error, process::ExitCode, time::Duration};
use tracing::{error, trace, warn};
use uuid::Uuid;

fn main() -> Result<ExitCode, Error> {
    logging::initialize()?;

    let thing_id = get_current_uuid();

    make_a_thing(thing_id)?;

    let mut retry = RetryWithDelayPolicy::new(
        FixedRetryCountPolicy::default().with_max_retry_count(10),
        RandomDurationPolicy::new(
            Duration::from_millis(500)..Duration::from_millis(4000),
        ));
    while retry.again() {
        if let Some(thing) = get_a_thing(&thing_id)? {
            println!("Yay, got a thing: {thing:?}");
            return Ok(ExitCode::SUCCESS);
        } else {
            retry.record();
        }
    }

    warn!("ran out of retries before retrieving a valid thing");
    Ok(ExitCode::FAILURE)
}

#[allow(dead_code)]
fn non_blocking(id: Uuid) -> Result<Option<ThingObject>, Error> {
    let mut retry = FixedRetryCountPolicy::default().with_max_retry_count(10);
    while retry.again() {
        match get_a_thing(&id) {
            Ok(obj) => return Ok(obj),
            Err(e) => {
                if retry.retry_on(&e) {
                    trace!(
                        "non_blocking => failed to get thing {id}, error: {e}, retrying? {}",
                        retry.again()
                    );
                    retry.record();
                } else {
                    error!(
                        "non_blocking => failed to get thing {id}, error: {e}",
                    );
                    return Err(e);
                }
            }
        }
    }
    error!("non_blocking => ran out of retries before retrieving a valid thing");
    Err(Error::other("retry count exceeded"))
}

#[allow(dead_code)]
fn blocking(id: Uuid) -> Result<ThingObject, Error> {
    let mut retry = RetryWithDelayPolicy::new(
        FixedRetryCountPolicy::default().with_max_retry_count(10),
        RandomDurationPolicy::new(
            Duration::from_millis(500)..Duration::from_millis(4000),
        ));
    while retry.again() {
        match get_a_thing(&id) {
            Ok(Some(thing)) => {
                return Ok(thing);
            }
            Ok(None) => {
                trace!(
                    "blocking => get thing for {id} returned an empty thing, retrying? {}",
                    retry.again()
                );
                retry.record();
            }
            Err(e) => {
                if retry.retry_on(&e) {
                    trace!(
                        "non_blocking => failed to get thing {id}, error: {e}, retrying? {}",
                        retry.again()
                    );
                    retry.record();
                } else {
                    error!(
                        "non_blocking => failed to get thing {id}, error: {e}",
                    );
                    return Err(e);
                }
            }
        }
    }
    error!("blocking => ran out of retries before retrieving a valid thing");
    Err(Error::other("retry count exceeded"))
}

#[inline]
fn get_current_uuid() -> Uuid {
    Uuid::new_v4()
}
