use event_integrity::DnaProperties;
use holochain::conductor::api::error::ConductorApiResult;
use holochain::prelude::*;
use holochain::sweettest::*;
use std::path::Path;

mod common;
use common::*;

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

#[tokio::test(flavor = "multi_thread")]
async fn unauthorized_agent_creates_event() {
    // Create a conductor with the standard config
    let mut conductors = SweetConductorBatch::from_standard_config_rendezvous(2).await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents institution
    let alice = SweetAgents::one(conductors[0].keystore()).await;
    let bob = SweetAgents::one(conductors[1].keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let app = conductors.setup_app_for_zipped_agents("test-app", &[alice, bob] , &[dna_file]).await.unwrap();


    let cells = app.cells_flattened();

    let bob_conductor = conductors.get(1).unwrap();
    let bob_zome = cells[1].zome("event");

    let event = get_full_valid_event(&bob_conductor, &bob_zome).await;

    // Bob creates an Event
    let err = bob_conductor
        .call_fallible::<_, ActionHash>(&bob_zome, "create_event", event.clone())
        .await
        .unwrap_err();

    assert!(err.to_string().contains("Only the institutions agent can create events"));
}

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
