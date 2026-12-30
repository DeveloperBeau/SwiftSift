/// The boundary between an experiment and a disposable process environment.
package protocol Running {
    /// Report the size of the executable at a trusted path.
    func executableBytes(at path: String) throws -> UInt64

    /// Run the tool once and capture observations before cleaning up.
    func run(_ request: Invocation) throws -> Observation
}
