use event_integrity::*;
use hdk::prelude::*;
use holochain::sweettest::{SweetConductor, SweetZome};

const FULL_EVENT_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../test_data/full_event.json"
));

const INVALID_EVENT_OUTCOME_INFORMATION_EVENT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../test_data/invalid_event_outcome_information_event.json"
));

const INVALID_EVENT_DATE_TIME_EVENT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../test_data/invalid_event_date_time_event.json"
));

const INVALID_EVENT_IDENTIFIER_EVENT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../test_data/invalid_event_identifier_event.json"
));

const INVALID_EVENT_TYPE_EVENT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../test_data/invalid_event_type_event.json"
));

const MINIMAL_VALID_EVENT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../test_data/minimal_valid_event.json"
));

const VALID_EVENT_PARTIAL_UNITS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../../test_data/valid_event_partial_units.json"
));

pub async fn get_invalid_event_outcome_information_event() -> Event {
    serde_json::from_str(INVALID_EVENT_OUTCOME_INFORMATION_EVENT).expect("invalid_event_outcome_information_event.json does not match Event")
}

pub async fn get_invalid_date_time_event() -> Event {
    serde_json::from_str(INVALID_EVENT_DATE_TIME_EVENT).expect("invalid_event_date_time_event.json does not match Event")
}

pub async fn get_invalid_event_identifier_event() -> Event {
    serde_json::from_str(INVALID_EVENT_IDENTIFIER_EVENT).expect("invalid_event_identifier_event.json does not match Event")
}

pub async fn get_valid_event_partial_units() -> Event {
    serde_json::from_str(VALID_EVENT_PARTIAL_UNITS).expect("valid_event_partial_units.json does not match Event")
}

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
