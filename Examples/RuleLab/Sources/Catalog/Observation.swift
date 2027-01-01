import Foundation

/// A completed process and the files it left behind.
package struct Observation {
    let status: Int32
    let output: Data
    let errors: Data
    let files: [Data]
    let paths: [String]
    let aliases: [String]
    let cost: Cost

    /// Record both streams, every output file, the actual input paths and process costs.
    package init(status: Int32, output: Data, errors: Data, files: [Data], paths: [String],
                 aliases: [String], cost: Cost) {
        self.status = status
        self.output = output
        self.errors = errors
        self.files = files
        self.paths = paths
        self.aliases = aliases
        self.cost = cost
    }
}
