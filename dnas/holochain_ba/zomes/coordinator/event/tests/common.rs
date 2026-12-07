use event_integrity::*;
use hdk::prelude::*;
use holochain::sweettest::{SweetConductor, SweetZome};

const FULL_EVENT_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../test_data/full_event.json"
));

const INVALID_EVENT_TYPE_EVENT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../test_data/invalid_event_type_event.json"
));

const MINIMAL_VALID_EVENT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../test_data/minimal_valid_event.json"
));

pub async fn get_full_valid_event(_conductor: &SweetConductor, _zome: &SweetZome) -> Event {
    serde_json::from_str(FULL_EVENT_JSON).expect("full_event.json does not match Event")
}

pub async fn get_minimal_valid_event() -> Event {
    serde_json::from_str(MINIMAL_VALID_EVENT).expect("minimal_valid_event.json does not match Event")
}

pub async fn get_invalid_event_type_event(_conductor: &SweetConductor, _zome: &SweetZome) -> Event {
    serde_json::from_str(INVALID_EVENT_TYPE_EVENT).expect("invalid_event_type_event.json does not match Event")
}

pub async fn create_event(conductor: &SweetConductor, zome: &SweetZome) -> Record {
    conductor
        .call(&zome, "create_event", get_full_valid_event(conductor, zome).await)
        .await
}
