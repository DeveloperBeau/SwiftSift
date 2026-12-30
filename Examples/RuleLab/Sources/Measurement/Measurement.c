#ifndef __APPLE__
#define _GNU_SOURCE
#endif
#include "Measurement.h"
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <paths.h>
#include <poll.h>
#include <signal.h>
#include <spawn.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static uint64_t now(void) {
    struct timespec instant;
    if (clock_gettime(CLOCK_MONOTONIC, &instant)) return 0;
    return (uint64_t)instant.tv_sec * 1000000000 + instant.tv_nsec;
}

static uint64_t microseconds(struct timeval value) {
    return (uint64_t)value.tv_sec * 1000000 + value.tv_usec;
}

static int workingDirectory(posix_spawn_file_actions_t *actions, const char *directory) {
#ifdef __APPLE__
#if __MAC_OS_X_VERSION_MAX_ALLOWED >= 260000
    if (__builtin_available(macOS 26.0, *)) {
        return posix_spawn_file_actions_addchdir(actions, directory);
    }
#endif
#endif
    return posix_spawn_file_actions_addchdir_np(actions, directory);
}

static int connectStream(posix_spawn_file_actions_t *actions, int ends[2], int target) {
    if (pipe(ends)) return errno;
    if (ends[0] < 3 || ends[1] < 3) return EBADF;
    int error = posix_spawn_file_actions_adddup2(actions, ends[1], target);
    if (!error) error = posix_spawn_file_actions_addclose(actions, ends[0]);
    if (!error) error = posix_spawn_file_actions_addclose(actions, ends[1]);
    return error;
}

int millisecondsRemaining(uint64_t instant, uint64_t deadline) {
    if (!instant || instant >= deadline) return 0;
    uint64_t difference = deadline - instant;
    uint64_t remaining = difference / 1000000 + (difference % 1000000 != 0);
    return remaining > INT_MAX ? INT_MAX : (int)remaining;
}

int acceptBytes(size_t size, size_t limit, size_t *count) {
    if (!count || *count > limit || size > limit - *count) return EFBIG;
    *count += size;
    return 0;
}

static int drain(struct pollfd *stream, uint8_t *buffer, size_t *count, size_t limit) {
    if (!stream->revents) return 0;
    // A one-byte probe distinguishes a full stream from an oversized one.
    uint8_t probe;
    size_t space = limit - *count;
    ssize_t size = read(stream->fd, space ? buffer + *count : &probe, space ? space : 1);
    if (size < 0) return errno == EINTR ? 0 : errno;
    if (size == 0) stream->fd = -1;
    return acceptBytes((size_t)size, limit, count);
}

int finishFailedCapture(int error, int child, void *context,
                        int (*stop)(void *, int), void (*reap)(void *, int)) {
    if (!error || child < 2 || !stop || !reap) return EINVAL;
    // Darwin can return EPERM for an exited group leader that still needs reaping.
    (void)stop(context, -child);
    reap(context, child);
    return error;
}

static int stopGroup(void *context, int group) {
    (void)context;
    return kill(group, SIGKILL);
}

static void reapChild(void *context, int child) {
    (void)context;
    uint64_t deadline = now() + 2000000000;
    for (;;) {
        pid_t state = waitpid(child, NULL, WNOHANG);
        if (state == child || (state < 0 && errno != EINTR)) return;
        if (!millisecondsRemaining(now(), deadline)) return;
        struct timespec pause = {0, 1000000};
        nanosleep(&pause, NULL);
    }
}

static int collect(pid_t child, int input[2], uint8_t *output, uint8_t *errors,
                   size_t limit, uint64_t start, int timeoutMS, Sample *result) {
    struct pollfd streams[2] = {{input[0], POLLIN, 0}, {input[1], POLLIN, 0}};
    struct rusage usage;
    int status = 0, error = 0;
    uint64_t deadline = start + (uint64_t)timeoutMS * 1000000;
    for (;;) {
        uint64_t instant = now();
        int remaining = millisecondsRemaining(instant, deadline);
        if (!remaining || error) {
            if (!error) error = instant ? ETIMEDOUT : EIO;
            return finishFailedCapture(error, child, NULL, stopGroup, reapChild);
        }
        if (streams[0].fd >= 0 || streams[1].fd >= 0) {
            int ready = poll(streams, 2, remaining);
            if (ready < 0 && errno != EINTR) error = errno;
            if (ready > 0) {
                error = drain(streams, output, &result->outputCount, limit);
                if (!error) error = drain(streams + 1, errors, &result->errorCount, limit);
            }
            continue;
        }
        pid_t state = wait4(child, &status, WNOHANG, &usage);
        if (state == child) break;
        if (state < 0 && errno != EINTR) {
            if (errno == ECHILD) return ECHILD;
            error = errno;
            continue;
        }
        struct timespec pause = {0, 50000};
        nanosleep(&pause, NULL);
    }
    uint64_t end = now();
    if (!WIFEXITED(status) || end <= start) return ECHILD;
    if (end >= deadline) return ETIMEDOUT;
    result->status = WEXITSTATUS(status);
    result->wallNS = end - start;
    result->cpuUS = microseconds(usage.ru_utime) + microseconds(usage.ru_stime);
#ifdef __APPLE__
    result->peakBytes = usage.ru_maxrss;
#else
    result->peakBytes = (uint64_t)usage.ru_maxrss * 1024;
#endif
    return 0;
}

int measure(char *const arguments[], char *const environment[], const char *directory,
            uint8_t *output, uint8_t *errors, size_t limit, int timeoutMS, Sample *result) {
    if (!arguments || !arguments[0] || arguments[0][0] != '/' || !environment ||
        !directory || !output || !errors || !result || timeoutMS < 1 || !limit) return EINVAL;
    *result = (Sample){0};
    posix_spawn_file_actions_t actions;
    posix_spawnattr_t attributes;
    int error = posix_spawn_file_actions_init(&actions);
    if (error) return error;
    error = posix_spawnattr_init(&attributes);
    if (error) {
        posix_spawn_file_actions_destroy(&actions);
        return error;
    }
    int out[2] = {-1, -1}, err[2] = {-1, -1};
    error = posix_spawnattr_setflags(&attributes, POSIX_SPAWN_SETPGROUP);
    if (!error) error = posix_spawnattr_setpgroup(&attributes, 0);
    if (!error) error = workingDirectory(&actions, directory);
    if (!error) error = posix_spawn_file_actions_addopen(&actions, STDIN_FILENO,
                                                          _PATH_DEVNULL, O_RDONLY, 0);
    if (!error) error = connectStream(&actions, out, STDOUT_FILENO);
    if (!error) error = connectStream(&actions, err, STDERR_FILENO);
    pid_t child;
    uint64_t start = now();
    if (!error && !start) error = EIO;
    if (!error) error = posix_spawn(&child, arguments[0], &actions, &attributes, arguments, environment);
    posix_spawnattr_destroy(&attributes);
    posix_spawn_file_actions_destroy(&actions);
    if (out[1] >= 0) close(out[1]);
    if (err[1] >= 0) close(err[1]);
    int readers[] = {out[0], err[0]};
    if (!error) error = collect(child, readers, output, errors, limit, start, timeoutMS, result);
    if (out[0] >= 0) close(out[0]);
    if (err[0] >= 0) close(err[0]);
    return error;
}
