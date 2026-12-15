use event_integrity::DnaProperties;
use holochain::prelude::*;
use holochain::sweettest::*;
use std::path::Path;

mod common;
use common::*;

// Scenario V1: Invalid event gets imported. EventIdentifier has the wrong format
// Expected result: Import gets rejected
#[tokio::test(flavor = "multi_thread")]
async fn import_invalid_event_invalid_event_identifier() {
    let mut conductor = SweetConductor::from_standard_config().await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents institution
    let alice = SweetAgents::one(conductor.keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let app = conductor.setup_app_for_agent("test-app", alice.clone(), &[dna_file]).await.unwrap();
    let zome = app.cells()[0].zome("event");

    let event = get_invalid_event_identifier_event().await;

    let err = conductor
        .call_fallible::<_, ActionHash>(&zome, "create_event", event.clone())
        .await
        .unwrap_err();

    assert!(err.to_string().contains("Invalid event identifier: The type has to be UUID and the value a valid UUID"));
}

// Scenario V2: EventIdentifier UUID is not unique. 
// Expected Result: Import gets rejected
#[tokio::test(flavor = "multi_thread")]
async fn import_duplicate_event_identifier() {
    let mut conductor = SweetConductor::from_standard_config().await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents institution
    let alice = SweetAgents::one(conductor.keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let app = conductor.setup_app_for_agent("test-app", alice.clone(), &[dna_file]).await.unwrap();

    let zome = app.cells()[0].zome("event");

    let event = get_full_valid_event(&conductor, &zome).await;

    let _: Record = conductor.call(&zome, "create_event", event.clone()).await;

    let err = conductor
        .call_fallible::<_, ActionHash>(&zome, "create_event", event.clone())
        .await
        .unwrap_err();

    assert!(err.to_string().contains("Event identifier is already used in the chain"));
}

// Scenario V3: Invalid event gets imported. In this case the event type carries an invalid value.
// Expected result: Import gets rejected
#[tokio::test(flavor = "multi_thread")]
async fn import_invalid_event_type() {
    let mut conductor = SweetConductor::from_standard_config().await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents institution
    let alice = SweetAgents::one(conductor.keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let app = conductor.setup_app_for_agent("test-app", alice.clone(), &[dna_file]).await.unwrap();
    let zome = app.cells()[0].zome("event");

    let event = get_invalid_event_type_event(&conductor, &zome).await;

    let err = conductor
        .call_fallible::<_, ActionHash>(&zome, "create_event", event.clone())
        .await
        .unwrap_err();

    assert!(err.to_string().contains("Invalid event type: Has to be either ingestion, migration or validation"));
}

// Scenario V4: Invalid event gets imported. EventDateTime has wrong format
// Expected result: Import gets rejected
#[tokio::test(flavor = "multi_thread")]
async fn import_invalid_event_date_time_event() {
    let mut conductor = SweetConductor::from_standard_config().await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents institution
    let alice = SweetAgents::one(conductor.keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let app = conductor.setup_app_for_agent("test-app", alice.clone(), &[dna_file]).await.unwrap();
    let zome = app.cells()[0].zome("event");

    let event = get_invalid_date_time_event().await;

    let err = conductor
        .call_fallible::<_, ActionHash>(&zome, "create_event", event.clone())
        .await
        .unwrap_err();

    assert!(err.to_string().contains("Invalid event date time: Timestamp has to follow ISO 8601 format"));
}

// Scenario V5: Invalid event gets imported. EventOutcome outside controlled vocabulary.
// Expected result: Import gets rejected
#[tokio::test(flavor = "multi_thread")]
async fn import_invalid_event_outcome_information_event() {
    let mut conductor = SweetConductor::from_standard_config().await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents institution
    let alice = SweetAgents::one(conductor.keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let app = conductor.setup_app_for_agent("test-app", alice.clone(), &[dna_file]).await.unwrap();
    let zome = app.cells()[0].zome("event");

    let event = get_invalid_event_outcome_information_event().await;

    let err = conductor
        .call_fallible::<_, ActionHash>(&zome, "create_event", event.clone())
        .await
        .unwrap_err();

    assert!(err.to_string().contains("Invalid event outcome: Has to be either success or failure"));
}



// Baseline test: The institution can publish valid events. Expected result: Event is created
#[tokio::test(flavor = "multi_thread")]
async fn create_event() {
    // Create a conductor with the standard config
    let mut conductor = SweetConductor::from_standard_config().await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents institution
    let alice = SweetAgents::one(conductor.keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let app = conductor.setup_app_for_agent("test-app", alice.clone(), &[dna_file]).await.unwrap();


    let zome = app.cells()[0].zome("event");

    let event = get_full_valid_event(&conductor, &zome).await;

    // Agent creates a Event
    let _: Record = conductor.call(&zome, "create_event", event.clone()).await;
}

// Baseline test: Valid event is published by the institution and read by a peer in the network.
// Expected result: Event gets published and can be read by a peer
#[tokio::test(flavor = "multi_thread")]
async fn create_and_read_event() {
    // Create conductors with the standard config
    let mut conductors = SweetConductorBatch::from_standard_config_rendezvous(2).await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents institution
    let alice = SweetAgents::one(conductors[0].keystore()).await;
    let bob = SweetAgents::one(conductors[1].keystore()).await;

    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let apps = conductors.setup_app_for_zipped_agents("test-app", &[alice, bob], &[dna_file]).await.unwrap();
    let cells = apps.cells_flattened();
    let alice_conductor = conductors.get(0).unwrap();
    let alice_zome = cells[0].zome("event");
    let bob_conductor = conductors.get(1).unwrap();
    let bob_zome = cells[1].zome("event");

    let event = get_full_valid_event(&alice_conductor, &alice_zome).await;

    // Alice creates a Event
    let record: Record = alice_conductor
        .call(&alice_zome, "create_event", event.clone())
        .await;

    // Wait for the created entry to be propagated to the other node.
    await_consistency(&cells).await.unwrap();

    // Bob gets the created Event
    let propagated_record: Record = bob_conductor
        .call(
            &bob_zome,
            "get_event",
            record.signed_action.hashed.hash.clone(),
        )
        .await;
    assert_eq!(record, propagated_record);
}
