use std::{path::Path, sync::Arc};

use redb::{Database, ReadableTable, TableDefinition};

use super::{error::DatabaseError, migration};

pub const AMANE_DATA: TableDefinition<&str, &[u8]> = TableDefinition::new("amane_data");

#[derive(Clone)]
pub struct DatabaseService {
    pub database: Arc<Database>,
}

impl DatabaseService {
    // --------------------------------------------------------
    // Initialization
    // --------------------------------------------------------

    pub fn open(path: impl AsRef<Path>) -> Result<Self, DatabaseError> {
        let database = Database::create(path)?;

        migration::migrate(&database)?;

        Ok(Self {
            database: Arc::new(database),
        })
    }

    // --------------------------------------------------------
    // Read
    // --------------------------------------------------------

    /// Read one namespaced record.
    pub fn get(&self, key: &str) -> Result<Option<Vec<u8>>, DatabaseError> {
        let read_txn = self.database.begin_read()?;

        let table = match read_txn.open_table(AMANE_DATA) {
            Ok(table) => table,
            Err(redb::TableError::TableDoesNotExist(_)) => {
                return Ok(None);
            }
            Err(error) => return Err(error.into()),
        };

        Ok(table.get(key)?.map(|value| value.value().to_vec()))
    }

    /// Return records matching a key prefix.
    ///
    /// Only the requested page of values is copied into memory.
    pub fn get_prefix_page(
        &self,
        prefix: &str,
        offset: usize,
        limit: usize,
    ) -> Result<Vec<(String, Vec<u8>)>, DatabaseError> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        let read_txn = self.database.begin_read()?;

        let table = match read_txn.open_table(AMANE_DATA) {
            Ok(table) => table,
            Err(redb::TableError::TableDoesNotExist(_)) => {
                return Ok(Vec::new());
            }
            Err(error) => return Err(error.into()),
        };

        let mut result = Vec::with_capacity(limit);
        let mut matched = 0usize;

        for entry in table.iter()? {
            let (key, value) = entry?;

            let key = key.value();

            if !key.starts_with(prefix) {
                continue;
            }

            if matched < offset {
                matched += 1;
                continue;
            }

            result.push((key.to_owned(), value.value().to_vec()));

            if result.len() >= limit {
                break;
            }
        }

        Ok(result)
    }

    /// Count records matching a key prefix.
    pub fn count_prefix(&self, prefix: &str) -> Result<usize, DatabaseError> {
        let read_txn = self.database.begin_read()?;

        let table = match read_txn.open_table(AMANE_DATA) {
            Ok(table) => table,
            Err(redb::TableError::TableDoesNotExist(_)) => {
                return Ok(0);
            }
            Err(error) => return Err(error.into()),
        };

        let mut count = 0usize;

        for entry in table.iter()? {
            let (key, _) = entry?;

            if key.value().starts_with(prefix) {
                count = count.saturating_add(1);
            }
        }

        Ok(count)
    }

    // --------------------------------------------------------
    // Write
    // --------------------------------------------------------

    /// Insert or update one record.
    pub fn put(&self, key: &str, value: &[u8]) -> Result<(), DatabaseError> {
        let write_txn = self.database.begin_write()?;

        {
            let mut table = write_txn.open_table(AMANE_DATA)?;

            table.insert(key, value)?;
        }

        write_txn.commit()?;

        Ok(())
    }

    /// Insert or update multiple records atomically.
    pub fn put_many(&self, entries: &[(String, Vec<u8>)]) -> Result<(), DatabaseError> {
        if entries.is_empty() {
            return Ok(());
        }

        let write_txn = self.database.begin_write()?;

        {
            let mut table = write_txn.open_table(AMANE_DATA)?;

            for (key, value) in entries {
                table.insert(key.as_str(), value.as_slice())?;
            }
        }

        write_txn.commit()?;

        Ok(())
    }

    // --------------------------------------------------------
    // Delete
    // --------------------------------------------------------

    /// Delete one record.
    pub fn remove(&self, key: &str) -> Result<(), DatabaseError> {
        let write_txn = self.database.begin_write()?;

        {
            let mut table = write_txn.open_table(AMANE_DATA)?;

            table.remove(key)?;
        }

        write_txn.commit()?;

        Ok(())
    }

    /// Delete multiple records atomically.
    pub fn remove_many(&self, keys: &[String]) -> Result<(), DatabaseError> {
        if keys.is_empty() {
            return Ok(());
        }

        let write_txn = self.database.begin_write()?;

        {
            let mut table = write_txn.open_table(AMANE_DATA)?;

            for key in keys {
                table.remove(key.as_str())?;
            }
        }

        write_txn.commit()?;

        Ok(())
    }
}
