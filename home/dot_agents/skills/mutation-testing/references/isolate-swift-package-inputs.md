# Isolate package inputs

On 2026-11-11, `swift-mutation-testing` 1.7.1 on macOS 27.2 Arm64 failed while copying `fsmonitor--daemon.ipc` from the main checkout.
The same committed package passed from a detached linked worktree, covering 438 changes with 420 detected and 18 unviable.
The run reported no survivor, timeout, uncovered change, or integrity warning.

For a committed release input, use Git's [detached linked worktree](https://git-scm.com/docs/git-worktree#_details) at the exact revision.
Its `.git` file points to administrative storage outside the copied input.
Keep shared Git configuration unchanged.
A checkout of `HEAD` doesn't include uncommitted work.

```sh
git worktree add --detach ../package-verification SOURCE_SHA
```

Run the pinned project task from that checkout with the authorized resource limits.
Trust a new mise configuration path only after confirming that its file matches the selected commit.
Keep credentials and unrelated local artifacts out of the checkout.
Put reusable build caches outside the copied input when the runner supports that separation.

Check package inputs and the full checkout diff after the run.
Investigate changes outside the package input closure.
Restore only known generated files in a newly created verification checkout.
A failed startup supplies no mutation result.
Don't accept a prior report after a failed startup.
