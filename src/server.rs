use rand::{distr::weighted::WeightedIndex, prelude::*};
use std::{io::Error, sync::LazyLock};
use tracing::trace;
use uuid::Uuid;

#[derive(Clone, Debug, Default)]
pub struct ThingObject {}

#[derive(Clone, Debug, Default)]
pub struct ThingRequest {}

pub fn post(id: Uuid, _create_this: ThingRequest) -> Result<(), Error> {
    trace!("post => server creating object for {id} asynchronously, please check back later");
    Ok(())
}

pub fn get(id: Uuid) -> Result<ThingObject, Error> {
    trace!("get => fetching object for {id}, the returned object may be empty");
    Ok(ThingObject::default())
}

const CHOICES: [bool; 2] = [false, true];
const WEIGHTS: [u32; 2] = [3, 1];
static DISTRIBUTION: LazyLock<WeightedIndex<u32>> =
    LazyLock::new(|| WeightedIndex::new(WEIGHTS).unwrap());

impl ThingObject {
    pub fn is_empty(&self) -> bool {
        let mut rng = rand::rng();
        CHOICES[DISTRIBUTION.sample(&mut rng)]
    }
}
