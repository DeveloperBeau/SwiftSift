# Local files

LocalFiles implements SourceReading and SourceWriting from [Domain](Domain.md). A caller supplies a FileAccessing implementation to both FileReader and FileWriter. SystemFiles supplies the Unix file operations. The tests use an in-memory disk.

## Reading

1. Require a regular file. Reject a final symbolic link. Request a nonblocking open without following a final link. Compare the handle with the original directory entry.
2. Read at most the original length plus one byte. Check the length, identity, owner, group, mode, link count and modification and status times on the handle and directory entry.
3. Return the exact UTF-8 source or an error. Leave line endings and the byte order mark intact.

## Writing

1. Open the original file for reading and writing without truncating it. Request an exclusive lock without waiting. Require one link, a write bit and no special mode bits. Compare the original bytes. Return immediately for unchanged content.
2. Try up to 64 names in the same directory. Create a new file exclusively and lock it. Require an empty private file with matching ownership. Skip collisions. Leave existing entries alone.
3. Write the replacement, restore Unix access bits and synchronize the new file. Check ownership, mode, link count, identity and bytes. Recheck the locked original and both directory entries.
4. Publish with one rename. On error, remove only a temporary entry whose identity still matches the handle. Report cleanup failures as well as the first error. Dropping the handles releases locks.

## A protected path

A caller can require the source and one protected path to refer to distinct regular files.

1. Compare the device and file number of both entries before opening the source. An inaccessible or nonregular protected path fails the request.
2. For a read, repeat the comparison before returning the bytes. For an unchanged write, repeat it after checking the original contents.
3. For a replacement, repeat the comparison after staging and before the last source check. An error discards only the verified temporary file.

This protects the file at the supplied path during each check. It does not pin the original protected file across calls.
Tests vary both identity fields. They simulate a missing path, a type change and a late alias. They count live handles, published replacements and removals.

## Limits

Use local files in a trusted directory. The open flags cover macOS and Linux on x86-64 and ARM64. Other Unix targets return an open error. An intermediate directory may be a symbolic link. This is a whole-file operation. Memory scales with the file size.

Locks coordinate cooperating writers. An unrelated process can ignore a lock or replace a path between the last check and rename or cleanup. The operating system does not compare the old contents during rename. Avoid concurrent edits. The reader and writer exchange source bytes. A new file with identical contents at the same path is indistinguishable between calls.

A successful rename replaces the file identity. The writer preserves the owner, group and Unix permission bits. It does not copy extended attributes, access control lists, file flags or timestamps. Avoid replacement when these matter. The rename does not guarantee directory durability after power loss.

## Tests

Behavior tests cover read failure, invalid UTF-8, changing metadata, access bits, name collisions and cleanup. Flow tests interleave stale writes, compare the complete sequence of file operations and check Unicode and line endings. Writer tests count live handles, check every ordinary Unix mode and stop at each failed publication step. In-memory cursors check bounded reads and rewind behavior. Separate tests cover platform flags and handle identity.
