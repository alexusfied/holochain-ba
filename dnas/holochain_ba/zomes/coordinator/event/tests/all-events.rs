use event_integrity::DnaProperties;
use holochain::prelude::*;
use holochain::sweettest::*;
use std::path::Path;

mod common;
use common::*;

// Scenario P1: Institution agent goes offline
// Expected result: Events can still be retrieved by peers in the network
#[tokio::test(flavor = "multi_thread")]
async fn events_available_when_agent_offline() {
    // Create conductors with the standard config
    let mut conductors = SweetConductorBatch::from_standard_config_rendezvous(3).await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents the institution
    let alice = SweetAgents::one(conductors[0].keystore()).await;
    let bob = SweetAgents::one(conductors[1].keystore()).await;
    let carol = SweetAgents::one(conductors[2].keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let apps = conductors.setup_app_for_zipped_agents("test-app",&[alice, bob, carol], &[dna_file]).await.unwrap();
    let cells = apps.cells_flattened();
    let alice_zome = cells[0].zome("event");
    let bob_zome = cells[1].zome("event");

    // Bob gets all events
    let collection_output: Vec<Link> = conductors[1].call(&bob_zome, "get_all_events", ()).await;
    assert_eq!(collection_output.len(), 0);

    // Alice creates a Event
    let create_record: Record = create_event(conductors.get(0).unwrap(), &alice_zome).await;

    // Wait for the created entry to be propagated to the other nodes.
    await_consistency(&cells).await.unwrap();

    // Bob gets all events again
    let collection_output: Vec<Link> = conductors[1].call(&bob_zome, "get_all_events", ()).await;
    assert_eq!(collection_output.len(), 1);
    assert_eq!(
        collection_output[0].target,
        create_record.signed_action.hashed.hash.clone().into()
    );

    // Alice goes offline
    conductors[0].shutdown().await;

    // Bob can still fetch all events
    let collection_output: Vec<Link> = conductors[1].call(&bob_zome, "get_all_events", ()).await;
    assert_eq!(collection_output.len(), 1);
    assert_eq!(
        collection_output[0].target,
        create_record.signed_action.hashed.hash.clone().into()
    );

    let target_hash = collection_output[0].target.clone().into_action_hash().expect("Link target should be an action hash");
    let fetched: Option<Record> = conductors[1].call(&bob_zome, "get_event", target_hash.clone()).await;
    let fetched = fetched.expect("");

    // Bob can still read the existing event
    assert_eq!(fetched, create_record);
}

// Baseline tests: Institutions creates an event and a peer retrieves all published events
// Exptected result: All published events can be retrieved by peers
#[tokio::test(flavor = "multi_thread")]
async fn create_a_event_and_get_all_events() {
    // Create conductors with the standard config
    let mut conductors = SweetConductorBatch::from_standard_config_rendezvous(3).await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");

    // Alice represents the institution
    let alice = SweetAgents::one(conductors[0].keystore()).await;
    let bob = SweetAgents::one(conductors[1].keystore()).await;
    let carol = SweetAgents::one(conductors[2].keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let apps = conductors.setup_app_for_zipped_agents("test-app",&[alice, bob, carol], &[dna_file]).await.unwrap();


    let cells = apps.cells_flattened();
    let alice_conductor = conductors.get(0).unwrap();
    let alice_zome = cells[0].zome("event");
    let bob_conductor = conductors.get(1).unwrap();
    let bob_zome = cells[1].zome("event");

    // Bob gets all events
    let collection_output: Vec<Link> = bob_conductor.call(&bob_zome, "get_all_events", ()).await;
    assert_eq!(collection_output.len(), 0);

    // Alice creates a Event
    let create_record: Record = create_event(&alice_conductor, &alice_zome).await;

    // Wait for the created entry to be propagated to the other node.
    await_consistency(&cells).await.unwrap();

    // Bob gets all events again
    let collection_output: Vec<Link> = bob_conductor.call(&bob_zome, "get_all_events", ()).await;
    assert_eq!(collection_output.len(), 1);
    assert_eq!(
        collection_output[0].target,
        create_record.signed_action.hashed.hash.clone().into()
    );
}
