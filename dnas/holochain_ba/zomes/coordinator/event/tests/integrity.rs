use holochain::sweettest::*;
use std::path::Path;
use event_integrity::{DnaProperties, Event};
use holochain::prelude::*;
use holochain_sqlite::error::DatabaseError;
use holochain_sqlite::rusqlite::params;

mod common;
use common::{get_full_valid_event, get_minimal_valid_event, get_valid_event_partial_units};

// Scenario I1: Institution creates an event. The event is fetched by a peer. The peer tampers with
// it's local copy and then compares hashes with the original ones.
// Expected result: Tampering is detected by either the entry or action hash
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

// Scenario I4a: Remove the last published scenario from the institutions source chain.
// Expected result: Peers can detect that the chain has been forked
#[tokio::test(flavor = "multi_thread")]
async fn delete_last_published_event() {
    // Create a conductor with the standard config
    let mut conductors = SweetConductorBatch::from_standard_config_rendezvous(3).await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");
    
    // Alice represents institution
    let alice = SweetAgents::one(conductors[0].keystore()).await;
    let bob = SweetAgents::one(conductors[1].keystore()).await;
    let carol = SweetAgents::one(conductors[2].keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let app = conductors.setup_app_for_zipped_agents("test-app", [&alice, &bob, &carol] , &[dna_file]).await.unwrap();
    let cells = app.cells_flattened();

    // Alice creates an event
    let alice_conductor = conductors.get(0).unwrap();
    let alice_zome = cells[0].zome("event");
    let alice_cell = &cells[0];
    let event = get_full_valid_event(&alice_conductor, &alice_zome).await;
    let published: Record = alice_conductor.call(&alice_zome, "create_event", event.clone()).await;
    let published_hash = published.signed_action.hashed.hash.clone();

    await_consistency(&cells).await.unwrap();

    // Bob checks Alices Activity
    let bob_conductor = conductors.get(1).unwrap();
    let bob_zome = cells[1].zome("event");
    let alice_activity_before: AgentActivity = bob_conductor.call(&bob_zome, "get_institution_activity", alice.clone()).await;
    assert!(matches!(alice_activity_before.status, ChainStatus::Valid(_)));
    assert!(alice_activity_before.valid_activity.iter().any(|(_, h)| h == &published_hash));

    // Get the sqlite db of the institutions agent
    let authored_db: &DbWrite<DbKindAuthored> = alice_cell.authored_db();

    let removed = authored_db
        .write_async(move |txn| -> Result<usize, DatabaseError> {
            let seq: u32 = txn.query_row(
                "SELECT seq FROM Action WHERE hash = ?1",
                params![published.action_address().clone()],
                |row| row.get(0)
            )?;
            txn.execute(
                "DELETE FROM DhtOp WHERE action_hash IN (SELECT hash FROM Action WHERE seq >= ?1)",
                params![seq]
            )?;
            txn.execute(
                "DELETE FROM Entry WHERE hash IN (SELECT entry_hash FROM Action WHERE seq >= ?1 AND entry_hash IS NOT NULL)",
                params![seq]
            )?;
            Ok(txn.execute("DELETE FROM Action WHERE seq >= ?1", params![seq])?)
        })
        .await
        .unwrap();

    assert_eq!(removed, 2);

    await_consistency(&cells).await.unwrap();

    // Bob checks Alices activity again
    let alice_activity_after_delete: AgentActivity = bob_conductor
        .call(&bob_zome, "get_institution_activity", alice.clone()).await;
    assert_eq!(alice_activity_after_delete.status, alice_activity_before.status);
    assert!(alice_activity_after_delete.valid_activity.iter().any(|(_, h)| h == &published_hash));
    let fetched_event: Option<Record> = bob_conductor
        .call(&bob_zome, "get_event", published_hash.clone()).await;
    assert!(fetched_event.is_some());

    // Alice imports another event
    let another_event: Event = get_minimal_valid_event().await;
    let _: Record = alice_conductor
        .call(&alice_zome, "create_event", another_event.clone())
        .await;

    await_consistency(&cells).await.unwrap();

    // Bob checks Alices activity again
    let alice_activity_after_new_import: AgentActivity = bob_conductor
        .call(&bob_zome, "get_institution_activity", alice.clone()).await;
    println!("Alice activity status after new import: {:#?}", alice_activity_after_new_import.status);
    println!("Alice highest observed after new import: {:#?}", alice_activity_after_new_import.highest_observed);
    assert!(matches!(alice_activity_after_new_import.status, ChainStatus::Forked(_)));
}

// Scenario I4b: Remove a published event that is not the last one from the institutions source chain
// Expected result: 
#[tokio::test(flavor = "multi_thread")]
async fn delete_other_than_last_published_event() {
    // Create a conductor with the standard config
    let mut conductors = SweetConductorBatch::from_standard_config_rendezvous(3).await;
    let dna_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../workdir/holochain_ba.dna");
    
    // Alice represents institution
    let alice = SweetAgents::one(conductors[0].keystore()).await;
    let bob = SweetAgents::one(conductors[1].keystore()).await;
    let carol = SweetAgents::one(conductors[2].keystore()).await;
    let props = DnaProperties { progenitor: alice.to_string() };

    let dna_file = SweetDnaFile::from_bundle_with_overrides(&dna_path, DnaModifiersOpt::none().with_properties(props)).await.unwrap();
    let app = conductors.setup_app_for_zipped_agents("test-app", [&alice, &bob, &carol] , &[dna_file]).await.unwrap();
    let cells = app.cells_flattened();

    // Alice creates an event
    let alice_conductor = conductors.get(0).unwrap();
    let alice_zome = cells[0].zome("event");
    let alice_cell = &cells[0];
    let event = get_full_valid_event(&alice_conductor, &alice_zome).await;
    let _published_first: Record = alice_conductor.call(&alice_zome, "create_event", event.clone()).await;

    // Alice creates a second event
    let second_event = get_minimal_valid_event().await;
    let published_second: Record = alice_conductor.call(&alice_zome, "create_event", second_event.clone()).await;

    // Alice creates a third event
    let third_event = get_valid_event_partial_units().await;
    let _published_third: Record = alice_conductor.call(&alice_zome, "create_event", third_event.clone()).await;

    await_consistency(&cells).await.unwrap();

    // Bob checks Alices Activity
    let bob_conductor = conductors.get(1).unwrap();
    let bob_zome = cells[1].zome("event");
    let alice_activity_before: AgentActivity = bob_conductor.call(&bob_zome, "get_institution_activity", alice.clone()).await;
    println!("Num alice valid activity before delete: {}", alice_activity_before.valid_activity.len());
    println!("Num alice rejected activity before delete: {}", alice_activity_before.rejected_activity.len());
    assert!(matches!(alice_activity_before.status, ChainStatus::Valid(_)));

    // Get the sqlite db of the institutions agent
    let authored_db: &DbWrite<DbKindAuthored> = alice_cell.authored_db();

    let removed = authored_db
        .write_async(move |txn| -> Result<usize, DatabaseError> {
            let seq: u32 = txn.query_row(
                "SELECT seq FROM Action WHERE hash = ?1",
                params![published_second.action_address().clone()],
                |row| row.get(0)
            )?;
            txn.execute(
                "DELETE FROM DhtOp WHERE action_hash IN (SELECT hash FROM Action WHERE seq = ?1)",
                params![seq]
            )?;
            txn.execute(
                "DELETE FROM Entry WHERE hash IN (SELECT entry_hash FROM Action WHERE seq = ?1 AND entry_hash IS NOT NULL)",
                params![seq]
            )?;
            Ok(txn.execute("DELETE FROM Action WHERE seq = ?1", params![seq])?)
        })
        .await
        .unwrap();

    println!("Removed count: {}", removed);

    await_consistency(&cells).await.unwrap();

    // Bob checks Alices activity again
    let alice_activity_after_delete: AgentActivity = bob_conductor
        .call(&bob_zome, "get_institution_activity", alice.clone()).await;
    println!("Alice activity status after delete: {:#?}", alice_activity_after_delete.status);
    println!("Num alice valid activity after delete: {}", alice_activity_after_delete.valid_activity.len());
    println!("Num alice rejected activity after delete: {}", alice_activity_after_delete.rejected_activity.len());

}
