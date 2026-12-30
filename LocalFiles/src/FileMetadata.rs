/// The identity and access attributes checked for each local file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FileMetadata {
    /// The device containing the file.
    pub device: u64,
    /// The file number on that device.
    pub number: u64,
    /// The count of hard links.
    pub links: u64,
    /// The numeric owner identifier.
    pub owner: u32,
    /// The numeric group identifier.
    pub group: u32,
    /// The Unix access and special mode bits.
    pub mode: u32,
    /// The length in bytes at inspection.
    pub length: u64,
    /// The last content change as Unix seconds and nanoseconds.
    pub modified: (i64, i64),
    /// The last status change as Unix seconds and nanoseconds.
    pub changed: (i64, i64),
    /// Whether the item is a regular file without following a final symbolic link.
    pub isRegular: bool,
}

impl FileMetadata {
    pub(super) fn hasSameOwnership(self, other: Self) -> bool {
        self.owner == other.owner && self.group == other.group
    }

    pub(super) fn identifies(self, other: Self) -> bool {
        self.isRegular
            && other.isRegular
            && self.device == other.device
            && self.number == other.number
    }
}

#[cfg(test)]
mod tests {
    use super::FileMetadata;
    #[test]
    fn identityRequiresTwoRegularFilesOnTheSameDeviceWithTheSameNumber() {
        let original = FileMetadata {
            device: 32,
            number: 7,
            links: 1,
            owner: 1,
            group: 1,
            mode: 0o600,
            length: 3,
            modified: (1, 0),
            changed: (1, 0),
            isRegular: true,
        };
        assert!(original.identifies(FileMetadata {
            length: 8,
            mode: 0o744,
            ..original
        }));
        for other in [
            FileMetadata {
                isRegular: false,
                ..original
            },
            FileMetadata {
                number: 8,
                ..original
            },
            FileMetadata {
                device: 33,
                ..original
            },
        ] {
            assert!(!original.identifies(other));
            assert!(!other.identifies(original));
        }
    }
}
