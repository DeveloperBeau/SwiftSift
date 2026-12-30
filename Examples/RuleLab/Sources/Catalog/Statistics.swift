/// Process costs for a fixed series of measured trials.
struct Statistics: Encodable {
    let samples: [Cost]
    let medianWallNS: UInt64
    let p95WallNS: UInt64
    let medianCPUUS: UInt64
    let p95CPUUS: UInt64
    let maximumPeakBytes: UInt64

    init(_ samples: [Cost]) throws {
        guard !samples.isEmpty, !samples.count.isMultiple(of: 2),
              samples.allSatisfy({ $0.wallNS > 0 && $0.peakBytes > 0 })
        else { throw RuleCatalog.Failure.usage }
        self.samples = samples
        let middle = samples.count / 2
        // Nearest rank uses the ceiling of 95 percent, then converts to zero-based indexing.
        let tail = samples.count - samples.count / 20 - 1
        let wall = samples.map(\.wallNS).sorted()
        let cpu = samples.map(\.cpuUS).sorted()
        medianWallNS = wall[middle]
        p95WallNS = wall[tail]
        medianCPUUS = cpu[middle]
        p95CPUUS = cpu[tail]
        maximumPeakBytes = samples.map(\.peakBytes).max() ?? 0
    }
}

extension Cost {
    func followed(by next: Cost) throws -> Cost {
        let (wall, wallOverflow) = wallNS.addingReportingOverflow(next.wallNS)
        let (cpu, cpuOverflow) = cpuUS.addingReportingOverflow(next.cpuUS)
        guard !wallOverflow, !cpuOverflow else { throw RuleCatalog.Failure.usage }
        return Cost(wallNS: wall, cpuUS: cpu, peakBytes: max(peakBytes, next.peakBytes))
    }
}
