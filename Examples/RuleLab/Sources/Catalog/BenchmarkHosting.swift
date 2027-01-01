/// A process host that keeps a distinct temporary home for each executable during one benchmark.
package protocol BenchmarkHosting: Running {
    /// Run all trials with stable homes and remove them before returning to the caller.
    func withHomes<Result>(for executables: [String], run: (any Running) throws -> Result) throws -> Result
}
