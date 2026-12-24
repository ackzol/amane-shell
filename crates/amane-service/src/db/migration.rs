use redb::{Database, TableDefinition};

use super::{error::DatabaseError, service::AMANE_DATA};

const AMANE_META: TableDefinition<&str, u64> = TableDefinition::new("amane_meta");

const SCHEMA_VERSION: &str = "schema_version";

const CURRENT_VERSION: u64 = 1;

/// Run database migrations.
pub fn migrate(database: &Database) -> Result<(), DatabaseError> {
    let mut version = {
        let read_txn = database.begin_read()?;

        match read_txn.open_table(AMANE_META) {
            Ok(table) => table
                .get(SCHEMA_VERSION)?
                .map(|value| value.value())
                .unwrap_or(0),

            Err(redb::TableError::TableDoesNotExist(_)) => 0,

            Err(error) => return Err(error.into()),
        }
    };

    while version < CURRENT_VERSION {
        let next_version = version + 1;

        let write_txn = database.begin_write()?;

        match next_version {
            1 => migration_v1(&write_txn)?,

            _ => {
                return Err(DatabaseError::UnsupportedMigration(next_version));
            }
        }

        {
            let mut meta = write_txn.open_table(AMANE_META)?;

            meta.insert(SCHEMA_VERSION, next_version)?;
        }

        write_txn.commit()?;

        version = next_version;
    }

    Ok(())
}

/// Initial Amane database schema.
fn migration_v1(write_txn: &redb::WriteTransaction) -> Result<(), DatabaseError> {
    let _table = write_txn.open_table(AMANE_DATA)?;

    Ok(())
}
