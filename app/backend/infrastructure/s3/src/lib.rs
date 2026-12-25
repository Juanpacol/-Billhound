//! Invoice storage on S3.

use std::time::Duration;

use async_trait::async_trait;
use aws_sdk_s3::{
    Client,
    config::{Builder, RequestChecksumCalculation},
    error::{ProvideErrorMetadata, SdkError},
    presigning::PresigningConfig,
};
use billhound_application::{AppError, ports::InvoiceStorage};
use billhound_domain::InvoiceId;

const LINK_DURATION: Duration = Duration::from_secs(5 * 60);
const MAX_PDF_BYTES: i64 = 10 * 1024 * 1024;

pub struct S3Storage {
    client: Client,
    bucket: String,
}

impl S3Storage {
    /// Logs in with the AWS credentials of the environment. Create it once for
    /// the whole program.
    pub async fn connect(bucket: &str) -> Self {
        let config = aws_config::load_from_env().await;
        Self::new(Builder::from(&config), bucket)
    }

    fn new(config: Builder, bucket: &str) -> Self {
        // By default, an upload link has the checksum of an empty file, and S3
        // rejects the real one.
        let config = config
            .request_checksum_calculation(RequestChecksumCalculation::WhenRequired)
            .build();
        Self {
            client: Client::from_conf(config),
            bucket: bucket.to_owned(),
        }
    }
}

#[async_trait]
impl InvoiceStorage for S3Storage {
    async fn upload_url(&self, id: InvoiceId) -> Result<String, AppError> {
        let link = self
            .client
            .put_object()
            .bucket(&self.bucket)
            .key(key(id))
            .content_type("application/pdf")
            .presigned(expiration()?)
            .await
            .map_err(unavailable)?;
        Ok(link.uri().to_owned())
    }

    async fn download_url(&self, id: InvoiceId) -> Result<String, AppError> {
        let link = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key(id))
            .presigned(expiration()?)
            .await
            .map_err(unavailable)?;
        Ok(link.uri().to_owned())
    }

    async fn read_pdf(&self, id: InvoiceId) -> Result<Vec<u8>, AppError> {
        let file = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(key(id))
            .send()
            .await
            .map_err(|error| match error.code() {
                Some("NoSuchKey") => AppError::NotFound,
                _ => unavailable(error),
            })?;
        // S3 sends the size first, so a large file is never downloaded.
        if file
            .content_length()
            .is_none_or(|size| size > MAX_PDF_BYTES)
        {
            return Err(AppError::Unreadable);
        }
        let bytes = file
            .body
            .collect()
            .await
            .map_err(|_| AppError::Unavailable("S3 stopped in the middle of a file".into()))?;
        Ok(bytes.to_vec())
    }
}

fn key(id: InvoiceId) -> String {
    format!("invoices/{id}.pdf")
}

fn expiration() -> Result<PresigningConfig, AppError> {
    PresigningConfig::expires_in(LINK_DURATION)
        .map_err(|error| AppError::Unavailable(error.to_string()))
}

/// Uses only the error code, because the full error can have the signed link.
fn unavailable<E: ProvideErrorMetadata, R>(error: SdkError<E, R>) -> AppError {
    let code = error.code().unwrap_or("no answer");
    AppError::Unavailable(format!("S3 failed: {code}"))
}

#[cfg(test)]
mod tests {
    use aws_sdk_s3::config::{BehaviorVersion, Credentials, Region};

    use super::*;

    /// Signing a link does not use the network.
    fn storage() -> S3Storage {
        let config = Builder::new()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new("us-east-1"))
            .credentials_provider(Credentials::new("test", "test", None, None, "test"));
        S3Storage::new(config, "test-bucket")
    }

    #[tokio::test]
    async fn links_are_for_one_file_and_last_five_minutes() {
        let id = InvoiceId::random();
        let storage = storage();
        for link in [
            storage.upload_url(id).await.unwrap(),
            storage.download_url(id).await.unwrap(),
        ] {
            assert!(link.starts_with("https://test-bucket.s3."), "{link}");
            assert!(link.contains(&format!("/invoices/{id}.pdf?")), "{link}");
            assert!(link.contains("X-Amz-Expires=300"), "{link}");
        }
    }

    #[tokio::test]
    async fn an_upload_link_signs_the_file_type_and_no_checksum() {
        let link = storage().upload_url(InvoiceId::random()).await.unwrap();
        assert!(link.contains("content-type"), "{link}");
        assert!(!link.contains("checksum"), "{link}");
    }
}
