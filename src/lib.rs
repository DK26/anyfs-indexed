//! # anyfs-indexed
//!
//! Hybrid SQLite+blob backend for AnyFS - virtual paths with disk blob storage.
//!
//! ## Features
//!
//! - Virtual path index in SQLite
//! - File content as disk blobs
//! - Content-addressed deduplication
//! - Large file support
//!
//! ## Example
//!
//! ```rust,ignore
//! use anyfs::FileStorage;
//! use anyfs_indexed::IndexedBackend;
//!
//! let backend = IndexedBackend::builder()
//!     .index_path("index.db")
//!     .blob_dir("blobs/")
//!     .build()?;
//!
//! let fs = FileStorage::new(backend);
//! fs.write("/hello.txt", b"Hello!")?;
//! ```

#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

// TODO: Implementation coming soon
// This is a placeholder crate to reserve the name on crates.io

/// Placeholder for IndexedBackend
pub struct IndexedBackend {
    _private: (),
}

/// Builder for IndexedBackend
pub struct IndexedBackendBuilder {
    _private: (),
}

impl IndexedBackend {
    /// Creates a new builder for IndexedBackend
    pub fn builder() -> IndexedBackendBuilder {
        IndexedBackendBuilder { _private: () }
    }
}

impl IndexedBackendBuilder {
    /// Sets the path for the SQLite index database
    pub fn index_path(self, _path: &str) -> Self {
        self
    }

    /// Sets the directory for blob storage
    pub fn blob_dir(self, _path: &str) -> Self {
        self
    }

    /// Builds the IndexedBackend (not yet implemented)
    pub fn build(self) -> Result<IndexedBackend, std::io::Error> {
        todo!("IndexedBackend is not yet implemented")
    }
}
