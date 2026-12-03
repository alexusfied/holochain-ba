use event_integrity::DnaProperties;
use event_integrity::Event;
use holochain::conductor::api::error::ConductorApiResult;
use holochain::prelude::*;
use holochain::sweettest::*;
use std::path::Path;

mod common;
use common::*;

#[tokio::test(flavor = "multi_thread")]
async fn change_event_content_after_publishing() {
    // Create a conductor with the standard config
    let mut conductors = SweetConductorBatch::from_standard_config_rendezvous(2).await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents institution
    let alice = SweetAgents::one(conductors[0].keystore()).await;
    let bob = SweetAgents::one(conductors[1].keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let app = conductors.setup_app_for_zipped_agents("test-app", &[alice, bob] , &[dna_file]).await.unwrap();

    // Alice creates an event
    let alice_conductor = conductors.get(0).unwrap();
    let alice_zome = app.cells_flattened()[0].zome("event");
    let event = get_full_valid_event(&alice_conductor, &alice_zome).await;
    let published: Record = alice_conductor.call(&alice_zome, "create_event", event.clone()).await;
    let published_action_hash = published.action_address().clone();

    await_consistency(&app.cells_flattened()).await.unwrap();

    // Bob fetches the event
    let bob_conductor = conductors.get(1).unwrap();
    let bob_zome = app.cells_flattened()[1].zome("event");
    let fetched_record: Option<Record> = bob_conductor.call(&bob_zome, "get_event", published_action_hash.clone()).await;
    let fetched_record = fetched_record.expect("Bob could not fetch the event");

    // Bob tampers with his local copy
    let mut tampered_event: Event = fetched_record.entry().to_app_option().unwrap().unwrap();
    tampered_event.event_outcome_information[0].event_outcome = Some("failure".to_string());
    let tampered_entry = Entry::try_from(&tampered_event).unwrap();
    let tampered_entry_hash = EntryHash::with_data_sync(&tampered_entry);

    // Tampering is detected: Entry hashes no longer match
    assert_ne!(&tampered_entry_hash, fetched_record.action().entry_hash().unwrap());

    // If the entry hash is also replaced, then the tampering is caught via the action hash
    let mut tampered_action = fetched_record.action().clone();
    match &mut tampered_action {
        Action::Create(create) => create.entry_hash = tampered_entry_hash,
        _ => panic!("Expected a Create action"),
    }
    let tampered_hashed = ActionHashed::from_content_sync(tampered_action);
    assert_ne!(tampered_hashed.as_hash(), &published_action_hash);

    let tampered_signed = SignedActionHashed::with_presigned(tampered_hashed, fetched_record.signature().clone());
    assert!(tampered_signed.verify_signature().await.is_err());
}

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

    let result: ConductorApiResult<ActionHash> = conductor
        .call_fallible(&zome, "create_event", event.clone())
        .await;

    assert!(result.is_err());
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

    let result: ConductorApiResult<ActionHash> = conductor
        .call_fallible(&zome, "create_event", event.clone())
        .await;

    assert!(result.is_err());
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
    let result: ConductorApiResult<Record> = bob_conductor.call_fallible(&bob_zome, "create_event", event).await;

    assert!(result.is_err())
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
