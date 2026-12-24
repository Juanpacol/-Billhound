use std::{collections::HashMap, sync::Mutex};

use async_trait::async_trait;
use billhound_application::{AppError, ports::InvoiceStorage};
use billhound_domain::InvoiceId;

/// Keeps files in memory. Its links lead nowhere.
#[derive(Default)]
pub struct FakeStorage {
    files: Mutex<HashMap<InvoiceId, Vec<u8>>>,
}

impl FakeStorage {
    /// Acts as the browser that uploads the PDF.
    pub fn put(&self, id: InvoiceId, pdf: Vec<u8>) {
        self.files.lock().unwrap().insert(id, pdf);
    }
}

#[async_trait]
impl InvoiceStorage for FakeStorage {
    async fn upload_url(&self, id: InvoiceId) -> Result<String, AppError> {
        Ok(format!("http://fake-storage.localhost/upload/{id}"))
    }

    async fn download_url(&self, id: InvoiceId) -> Result<String, AppError> {
        Ok(format!("http://fake-storage.localhost/download/{id}"))
    }

    async fn read_pdf(&self, id: InvoiceId) -> Result<Vec<u8>, AppError> {
        let files = self.files.lock().unwrap();
        files.get(&id).cloned().ok_or(AppError::NotFound)
    }
}
