use redb::TableDefinition;
use std::{
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

const AMANE_META: TableDefinition<&str, u64> = TableDefinition::new("amane_meta");

const AMANE_DATA: TableDefinition<&str, &[u8]> = TableDefinition::new("amane_data");

const SCHEMA_VERSION: &str = "schema_version";

use crate::db::{DatabaseService, migration::migrate};

fn create_database() -> (DatabaseService, PathBuf) {
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    let path = std::env::temp_dir().join(format!("amane-db-test-{id}.redb"));

    let database = DatabaseService::open(&path).expect("Failed to open test database");

    migrate(database.database.as_ref()).expect("Failed to run database migrations");

    (database, path)
}

fn cleanup(database: DatabaseService, path: PathBuf) {
    drop(database);
    let _ = std::fs::remove_file(path);
}

#[test]
fn database_opens_successfully() {
    let (database, path) = create_database();

    assert_eq!(database.get("missing").unwrap(), None);

    cleanup(database, path);
}

#[test]
fn insert_and_read_value() {
    let (database, path) = create_database();

    database
        .put("wallx:wallpaper:001", b"wallpaper-data")
        .unwrap();

    let value = database.get("wallx:wallpaper:001").unwrap();

    assert_eq!(value, Some(b"wallpaper-data".to_vec()));

    cleanup(database, path);
}

#[test]
fn read_missing_key() {
    let (database, path) = create_database();

    let value = database.get("unknown:key").unwrap();

    assert_eq!(value, None);

    cleanup(database, path);
}

#[test]
fn update_existing_value() {
    let (database, path) = create_database();

    database.put("test:key", b"old").unwrap();
    database.put("test:key", b"new").unwrap();

    let value = database.get("test:key").unwrap();

    assert_eq!(value, Some(b"new".to_vec()));

    cleanup(database, path);
}

#[test]
fn remove_existing_key() {
    let (database, path) = create_database();

    database.put("test:key", b"value").unwrap();
    database.remove("test:key").unwrap();

    assert_eq!(database.get("test:key").unwrap(), None);

    cleanup(database, path);
}

#[test]
fn insert_multiple_values() {
    let (database, path) = create_database();

    let entries = vec![
        ("wallx:001".to_string(), b"first".to_vec()),
        ("wallx:002".to_string(), b"second".to_vec()),
        ("launcher:001".to_string(), b"third".to_vec()),
    ];

    database.put_many(&entries).unwrap();

    assert_eq!(database.get("wallx:001").unwrap(), Some(b"first".to_vec()));
    assert_eq!(database.get("wallx:002").unwrap(), Some(b"second".to_vec()));
    assert_eq!(
        database.get("launcher:001").unwrap(),
        Some(b"third".to_vec())
    );

    cleanup(database, path);
}

#[test]
fn remove_multiple_values() {
    let (database, path) = create_database();

    let entries = vec![
        ("test:001".to_string(), b"first".to_vec()),
        ("test:002".to_string(), b"second".to_vec()),
    ];

    database.put_many(&entries).unwrap();

    database
        .remove_many(&["test:001".to_string(), "test:002".to_string()])
        .unwrap();

    assert_eq!(database.get("test:001").unwrap(), None);
    assert_eq!(database.get("test:002").unwrap(), None);

    cleanup(database, path);
}

#[test]
fn cloned_database_shares_data() {
    let (database, path) = create_database();

    let cloned = database.clone();

    database.put("shared:key", b"shared-value").unwrap();

    assert_eq!(
        cloned.get("shared:key").unwrap(),
        Some(b"shared-value".to_vec())
    );

    cleanup(database, path);
    drop(cloned);
}

#[test]
fn migration_creates_initial_schema() {
    let (database, path) = create_database();

    // Verify initial migration created the data table.
    let read_txn = database.database.begin_read().unwrap();

    let table = read_txn.open_table(AMANE_DATA);

    assert!(table.is_ok());

    drop(table);
    drop(read_txn);

    cleanup(database, path);
}

#[test]
fn migration_stores_schema_version() {
    let (database, path) = create_database();

    let read_txn = database.database.begin_read().unwrap();

    let meta = read_txn.open_table(AMANE_META).unwrap();

    let version = meta.get(SCHEMA_VERSION).unwrap().map(|value| value.value());

    assert_eq!(version, Some(1));

    drop(meta);
    drop(read_txn);

    cleanup(database, path);
}

#[test]
fn migration_is_idempotent() {
    let (database, path) = create_database();

    // Running migration again should not fail or change the schema.
    migrate(&database.database).unwrap();

    let read_txn = database.database.begin_read().unwrap();

    let meta = read_txn.open_table(AMANE_META).unwrap();

    let version = meta.get(SCHEMA_VERSION).unwrap().map(|value| value.value());

    assert_eq!(version, Some(1));

    drop(meta);
    drop(read_txn);

    cleanup(database, path);
}
