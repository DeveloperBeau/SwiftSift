/// Resource use of one process. Wall time includes process startup.
package struct Cost: Codable, Equatable, Sendable {
    let wallNS: UInt64
    let cpuUS: UInt64
    let peakBytes: UInt64

    /// Capture monotonic elapsed time, CPU time and peak resident bytes.
    package init(wallNS: UInt64, cpuUS: UInt64, peakBytes: UInt64) {
        self.wallNS = wallNS
        self.cpuUS = cpuUS
        self.peakBytes = peakBytes
    }
}
