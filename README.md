# anyfs-indexed

Hybrid SQLite+blob backend for [AnyFS](https://github.com/DK26/anyfs) - virtual paths with efficient disk blob storage.

> ⚠️ **Pre-release**: This crate is reserved for future development. Not yet functional.
>
> 📖 **Documentation**: See the [AnyFS Design Manual](https://dk26.github.io/anyfs-design-manual/) for full architecture and API documentation.

## Features

- **Virtual path index** - SQLite stores metadata and path mappings
- **Disk blob storage** - File content stored as disk files for efficiency
- **Content-addressed** - Deduplication via SHA-256 hashing
- **Large file support** - No SQLite BLOB size limitations
- **Path isolation** - Virtual paths completely decoupled from disk

## Installation

```toml
[dependencies]
anyfs-indexed = "0.1"
```

## Usage

```rust
use anyfs::FileStorage;
use anyfs_indexed::IndexedBackend;

let backend = IndexedBackend::builder()
    .index_path("index.db")
    .blob_dir("blobs/")
    .build()?;

let fs = FileStorage::new(backend);

// Virtual path stored in index, content in blobs/
fs.write("/documents/report.pdf", &pdf_bytes)?;
```

## Architecture

```
┌─────────────────────────────────────┐
│         Virtual Path Space          │
│  /documents/report.pdf              │
└──────────────┬──────────────────────┘
               │ SQLite Index
               ▼
┌─────────────────────────────────────┐
│  path │ blob_hash │ metadata        │
└──────────────┬──────────────────────┘
               │
               ▼
┌─────────────────────────────────────┐
│        Blob Storage (disk)          │
│  blobs/ab/abc123...blob             │
└─────────────────────────────────────┘
```

## Documentation

- **[AnyFS Design Manual](https://dk26.github.io/anyfs-design-manual/)** - Full architecture and API documentation
- **[IndexedBackend Design](https://dk26.github.io/anyfs-design-manual/architecture/indexed-realfs-backend.html)** - Detailed design document
- **[Hybrid Backend Design](https://dk26.github.io/anyfs-design-manual/architecture/hybrid-backend-design.html)** - Architecture overview
- **[Backends Guide](https://dk26.github.io/anyfs-design-manual/guides/backends-guide.html)** - Backend implementation details

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
