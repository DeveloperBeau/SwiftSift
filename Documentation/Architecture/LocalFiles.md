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

## Workspace writes

FileWriter.forWorkspace enables grouping when the file adapter supports synchronous writes on one device.
FileWriter.new always uses the ordinary path. SystemFiles enables groups only on macOS.

The adapter estimates the available file pairs once per multi-file fix.
It opens the current directory and duplicates its handle until it has one pair per input path or reaches the limit of 256 pairs.
It drops all probe handles before staging any source.
If fewer than two pairs fit or the directory cannot be opened, the command uses ordinary writes.

1. Retain verified changes without findings. Count the bytes of each path, original and revision. End the group at the available pair count, 256 files or 4 MiB. A larger file runs alone. Finish before reading a possible alias or a path on another device.
2. Prepare disjoint ranges of files with at most six workers including the caller. Up to four files use the caller alone. A failed thread start leaves its slots empty. After joining the workers, the caller fills only the missing slots.
3. Compare the locked source metadata with the entry captured when the change was queued. Check the temporary entry and its device before writing. Each slot uses a separate set of temporary names.
4. On macOS the adapter requests synchronous file integrity writes with O_SYNC. After setting permissions it checks and repeats the first byte at offset zero. This requests completion with the final mode. An empty replacement uses a direct sync instead.
5. Request a full flush through the last successfully prepared handle on that device. Wait for success before any rename. A failed flush prevents all prepared replacements in that group. A failed preparation retains its own error.
6. Verify the staged and original files and publish in input order. A failed replacement leaves other files eligible. Stop if reporting fails. Discard only owned temporary files. On abandonment the writer tries cleanup even though the stream cannot report a second error.

A group holds at most 512 locked file handles. The estimate reserves no handles. A concurrent process-wide change in descriptor use can still prevent opening a file.
The byte budget covers retained text and paths. It excludes allocation overhead, the current analysis and verification buffers.
Publication is atomic per file only. A successful replacement remains visible if another one fails.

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

Worker tests inject failed starts and check counts, ordering and exactly one preparation per slot.
The command tests run the grouped writer with an in-memory file adapter.
They verify device boundaries, changed entries, data and mode checks, cleanup, locks and ordered publication.
