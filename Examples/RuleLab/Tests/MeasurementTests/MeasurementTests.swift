import Measurement
import Testing

@Test func deadlineRoundsUpBeforeExpiryAndRejectsMissingTime() {
    #expect(millisecondsRemaining(0, 500) == 0)
    #expect(millisecondsRemaining(500, 499) == 0)
    #expect(millisecondsRemaining(500, 500) == 0)
    #expect(millisecondsRemaining(500, 501) == 1)
    #expect(millisecondsRemaining(500, 1_000_500) == 1)
    #expect(millisecondsRemaining(500, 1_000_501) == 2)
    #expect(millisecondsRemaining(1, UInt64.max) == Int32.max)
    for time in 1...256 {
        let now = UInt64(time)
        #expect(millisecondsRemaining(now, now + 30_000_000_000) == 30_000)
        #expect(millisecondsRemaining(now, now - 1) == 0)
    }
}

@Test func streamLimitAcceptsExactFillAndRejectsEveryExtraByteWithoutAdvancing() {
    for limit in 0...256 {
        var count = 0
        #expect(acceptBytes(limit / 2, limit, &count) == 0)
        #expect(count == limit / 2)
        #expect(acceptBytes(limit - limit / 2, limit, &count) == 0)
        #expect(count == limit)
        #expect(acceptBytes(1, limit, &count) != 0)
        #expect(acceptBytes(0, limit, &count) == 0)
        #expect(count == limit)
    }
    var count = 17
    #expect(acceptBytes(0, 16, &count) != 0)
    #expect(acceptBytes(0, 16, nil) != 0)
    #expect(acceptBytes(Int.max, 18, &count) != 0)
    #expect(count == 17)
}

@Test func signalFailureStillReapsOnlyTheOwnedChildAndPreservesTheOriginalError() {
    for response: Int32 in [-1, 0] {
        for child: Int32 in 2...65 {
            var actions: [Int32] = [response, 0, 0, 0]
            let error = actions.withUnsafeMutableBufferPointer { buffer in
                finishFailedCapture(27, child, buffer.baseAddress, { context, group in
                    guard let state = context?.assumingMemoryBound(to: Int32.self) else { return -1 }
                    state[1] += 1
                    state[2] = group
                    return state[0]
                }, { context, process in
                    guard let state = context?.assumingMemoryBound(to: Int32.self) else { return }
                    state[1] *= 2
                    state[3] += process
                })
            }
            #expect(error == 27)
            #expect(actions == [response, 2, -child, child])
        }
    }
}

@Test func invalidChildIdentifiersNeverReachTheSignalCallback() {
    for child: Int32 in [Int32.min, -1, 0, 1] {
        var called = false
        let code = finishFailedCapture(27, child, &called, { context, _ in
            context?.assumingMemoryBound(to: Bool.self).pointee = true
            return 0
        }, { context, _ in
            context?.assumingMemoryBound(to: Bool.self).pointee = true
        })
        #expect(code != 0)
        #expect(!called)
    }
}
