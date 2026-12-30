#pragma once
#include <stddef.h>
#include <stdint.h>

/// Exit status and resource usage for a single completed process.
typedef struct {
    int32_t status;
    uint64_t wallNS;
    uint64_t cpuUS;
    uint64_t peakBytes;
    size_t outputCount;
    size_t errorCount;
} Sample;

/// Return the remaining polling budget in milliseconds, rounded up, or zero at expiry.
int millisecondsRemaining(uint64_t instant, uint64_t deadline);

/// Advance the count and return zero, or return EFBIG without advancing for a null count or a limit violation.
int acceptBytes(size_t size, size_t limit, size_t *count);

/// Stop the owned group and reap the child after a failed capture, preserving the original failure.
int finishFailedCapture(int error, int child, void *context,
                        int (*stop)(void *, int), void (*reap)(void *, int));

/// Launch an absolute executable without a shell and capture two bounded streams.
int measure(char *const arguments[], char *const environment[], const char *directory,
            uint8_t *output, uint8_t *errors, size_t limit, int timeoutMS, Sample *result);
