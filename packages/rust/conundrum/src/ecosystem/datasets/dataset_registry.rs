//! The datasets notes can refer to by name, registered by the host before compiling.

use std::{
    collections::{HashMap, hash_map::DefaultHasher},
    hash::{Hash, Hasher},
    sync::{Arc, LazyLock},
};

use parking_lot::RwLock;

use crate::ecosystem::datasets::dataset::{Dataset, DatasetError};

/// A registered dataset, with a hash of its contents so cached plot data can tell when it changed.
pub struct RegisteredDataset {
    pub dataset: Dataset,
    pub fingerprint: u64,
}

static DATASETS: LazyLock<RwLock<HashMap<String, Arc<RegisteredDataset>>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

fn key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// Makes `dataset` available to notes as `data="<name>"`, replacing any dataset with that name.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn register_dataset(dataset: Dataset) {
    let mut hasher = DefaultHasher::new();
    for column in &dataset.columns {
        column.name.hash(&mut hasher);
        column.values.hash(&mut hasher);
    }
    let fingerprint = hasher.finish();
    DATASETS.write().insert(key(&dataset.name),
                            Arc::new(RegisteredDataset { dataset,
                                                         fingerprint }));
}

/// Reads CSV text (with a header row) and registers it under `name`.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn register_dataset_csv(name: String, csv: String) -> Result<(), DatasetError> {
    register_dataset(Dataset::from_csv(&name, &csv)?);
    Ok(())
}

/// Removes a dataset. Notes that use it show a "no dataset" message on their next render.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn remove_dataset(name: String) {
    DATASETS.write().remove(&key(&name));
}

/// The names of every registered dataset.
#[cfg_attr(feature = "uniffi", uniffi::export)]
pub fn registered_dataset_names() -> Vec<String> {
    let mut names: Vec<String> = DATASETS.read().values().map(|d| d.dataset.name.clone()).collect();
    names.sort();
    names
}

/// A registered dataset by name, ignoring case.
pub fn get_dataset(name: &str) -> Option<Arc<RegisteredDataset>> {
    DATASETS.read().get(&key(name)).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_and_finds_datasets_by_name() {
        register_dataset_csv("Registry_Test".to_string(), "a,b\n1,2\n".to_string()).unwrap();
        let found = get_dataset("registry_test").expect("Finds it ignoring case");
        assert_eq!(found.dataset.column("b").unwrap().numbers(), vec![2.0]);
        let before = found.fingerprint;
        register_dataset_csv("registry_test".to_string(), "a,b\n1,3\n".to_string()).unwrap();
        assert_ne!(get_dataset("registry_test").unwrap().fingerprint, before);
        remove_dataset("registry_test".to_string());
        assert!(get_dataset("registry_test").is_none());
    }
}
