use std::collections::HashMap;

use crate::model::{AuthCredentials, DownloadCategory, DownloadItem};

#[derive(Debug, Clone)]
pub struct DownloadRecord {
    pub item: DownloadItem,
    pub final_url: String,
    pub auth: Option<AuthCredentials>,
}

#[derive(Debug, Default)]
pub struct Registry {
    records: HashMap<String, DownloadRecord>,
    order: Vec<String>,
    category_paths: HashMap<DownloadCategory, String>,
}

impl Registry {
    pub fn from_parts(
        records: Vec<DownloadRecord>,
        category_paths: HashMap<DownloadCategory, String>,
    ) -> Self {
        let mut map = HashMap::with_capacity(records.len());
        let mut order = Vec::with_capacity(records.len());
        for record in records {
            let id = record.item.id.clone();
            order.push(id.clone());
            map.insert(id, record);
        }
        Self {
            records: map,
            order,
            category_paths,
        }
    }

    pub fn insert(&mut self, record: DownloadRecord) {
        let id = record.item.id.clone();
        if !self.records.contains_key(&id) {
            self.order.insert(0, id.clone());
        }
        self.records.insert(id, record);
    }

    pub fn get(&self, id: &str) -> Option<&DownloadRecord> {
        self.records.get(id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut DownloadRecord> {
        self.records.get_mut(id)
    }

    pub fn remove(&mut self, id: &str) -> Option<DownloadRecord> {
        self.order.retain(|existing| existing != id);
        self.records.remove(id)
    }

    pub fn list_items(&self) -> Vec<DownloadItem> {
        self.order
            .iter()
            .filter_map(|id| self.records.get(id).map(|r| r.item.clone()))
            .collect()
    }

    pub fn all_records(&self) -> Vec<&DownloadRecord> {
        self.order
            .iter()
            .filter_map(|id| self.records.get(id))
            .collect()
    }

    pub fn category_paths(&self) -> &HashMap<DownloadCategory, String> {
        &self.category_paths
    }

    pub fn get_category_path(&self, category: DownloadCategory) -> Option<&str> {
        self.category_paths.get(&category).map(String::as_str)
    }

    pub fn set_category_path(&mut self, category: DownloadCategory, path: String) {
        self.category_paths.insert(category, path);
    }
}
