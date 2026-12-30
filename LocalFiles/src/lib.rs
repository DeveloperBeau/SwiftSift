//! Local UTF-8 source reading and guarded same-directory replacement.
#[path = "FileAccessing.rs"]
mod Access;
mod Contents;
#[path = "FileMetadata.rs"]
mod Metadata;
#[path = "FileReader.rs"]
mod Reading;
#[path = "SystemFiles.rs"]
mod System;
#[path = "FileWriter.rs"]
mod Writing;

pub use crate::Access::FileAccessing;
pub use crate::Metadata::FileMetadata;
pub use crate::Reading::FileReader;
pub use crate::System::SystemFiles;
pub use crate::Writing::FileWriter;
