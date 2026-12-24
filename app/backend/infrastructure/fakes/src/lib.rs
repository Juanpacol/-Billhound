//! In-memory versions of the ports, for tests and local work.

mod check;
mod reader;
mod repository;
mod samples;
mod storage;

pub use check::check_repository;
pub use reader::FakeReader;
pub use repository::FakeRepository;
pub use storage::FakeStorage;
