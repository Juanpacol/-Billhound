//! These tests write files in a real bucket, so they are ignored by default.
//! Set S3_TEST_BUCKET to the name of a throwaway one.

use std::env;

use billhound_application::{AppError, ports::InvoiceStorage};
use billhound_domain::InvoiceId;
use billhound_s3::S3Storage;
use reqwest::{Client, StatusCode};

const PDF: &[u8] = include_bytes!("../../../../../fixtures/demo-1.pdf");
const TEN_MB: usize = 10 * 1024 * 1024;

async fn storage() -> S3Storage {
    let bucket = env::var("S3_TEST_BUCKET").expect("set S3_TEST_BUCKET to a throwaway bucket");
    S3Storage::connect(&bucket).await
}

/// Uploads like the browser does.
async fn upload(link: &str, file_type: &str, file: Vec<u8>) -> StatusCode {
    let request = Client::new().put(link).header("content-type", file_type);
    request.body(file).send().await.unwrap().status()
}

#[tokio::test]
#[ignore = "needs an S3 bucket"]
async fn a_pdf_goes_up_and_comes_back_through_the_links() {
    let storage = storage().await;
    let id = InvoiceId::random();
    let link = storage.upload_url(id).await.unwrap();
    let status = upload(&link, "application/pdf", PDF.to_vec()).await;
    assert_eq!(status, StatusCode::OK);

    assert_eq!(storage.read_pdf(id).await, Ok(PDF.to_vec()));

    let link = storage.download_url(id).await.unwrap();
    let file = reqwest::get(&link).await.unwrap();
    assert_eq!(file.headers()["content-type"], "application/pdf");
    assert_eq!(file.bytes().await.unwrap(), PDF);

    // Without the signature, the file is private.
    let (address, _) = link.split_once('?').unwrap();
    let status = reqwest::get(address).await.unwrap().status();
    assert_eq!(status, StatusCode::FORBIDDEN);
}

#[tokio::test]
#[ignore = "needs an S3 bucket"]
async fn an_upload_link_accepts_only_its_file_and_type() {
    let storage = storage().await;
    let id = InvoiceId::random();
    let link = storage.upload_url(id).await.unwrap();
    let status = upload(&link, "text/html", b"<p>hello</p>".to_vec()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    let other = InvoiceId::random();
    let changed = link.replace(&id.to_string(), &other.to_string());
    let status = upload(&changed, "application/pdf", PDF.to_vec()).await;
    assert_eq!(status, StatusCode::FORBIDDEN);

    assert_eq!(storage.read_pdf(id).await, Err(AppError::NotFound));
    assert_eq!(storage.read_pdf(other).await, Err(AppError::NotFound));
}

#[tokio::test]
#[ignore = "needs an S3 bucket"]
async fn a_file_over_ten_megabytes_is_unreadable() {
    let storage = storage().await;
    for (size, readable) in [(TEN_MB, true), (TEN_MB + 1, false)] {
        let id = InvoiceId::random();
        let link = storage.upload_url(id).await.unwrap();
        let status = upload(&link, "application/pdf", vec![0; size]).await;
        assert_eq!(status, StatusCode::OK);
        match storage.read_pdf(id).await {
            Ok(file) => assert!(readable && file.len() == size),
            Err(error) => assert!(!readable && error == AppError::Unreadable),
        }
    }
}

#[tokio::test]
#[ignore = "needs an S3 bucket"]
async fn a_bucket_that_does_not_exist_is_unavailable() {
    let storage = S3Storage::connect("billhound-this-bucket-does-not-exist").await;
    let result = storage.read_pdf(InvoiceId::random()).await;
    let expected = AppError::Unavailable("S3 failed: NoSuchBucket".into());
    assert_eq!(result, Err(expected));
}
