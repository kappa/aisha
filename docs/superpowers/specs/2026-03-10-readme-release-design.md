# README And Release Automation Design

## Goal

Add a project README that helps new users run `aisha`, and add GitHub Actions workflows so the project is validated on every push and can publish downloadable binaries on manual trigger.

## Scope

This design covers:

- A new `README.md`
- A CI workflow that runs on push and pull request
- A release workflow that runs manually and publishes binaries

This design does not change runtime behavior of `aisha`.

## README

The README should explain the project from a new user's perspective.

It should include:

- What `aisha` is
- How to configure `~/.aisharc`
- A real execution example as the first usage example
- A short example for stdin piping
- A short example for forwarded script arguments
- A note that prebuilt binaries are available from GitHub Releases
- A short note telling users which release asset to choose for Linux x86_64, Linux ARM64, Windows, Intel macOS, and Apple Silicon macOS

The first example should emphasize actual use instead of `--dry-run`, because the primary user goal is to download the binary and try it.

## CI Workflow

Add `.github/workflows/ci.yml`.

Trigger:

- `push`
- `pull_request`

Behavior:

- Check out the repository
- Install a Rust toolchain
- Restore or populate Cargo caches where convenient
- Run `cargo test -- --test-threads=1`
- Run `cargo build --release`

This keeps every push validated and also catches release-build regressions before a manual release is attempted.

## Release Workflow

Add `.github/workflows/release.yml`.

Trigger:

- `workflow_dispatch`

Inputs:

- A required release tag or version string, such as `v0.1.0`

Behavior:

- Build release binaries for:
  - Linux x86_64
  - Linux ARM64
  - macOS x86_64
  - macOS Apple Silicon
  - Windows x86_64
- Package each produced binary into a platform-appropriate archive
- Create the requested git tag from the current `main` commit if it does not already exist
- Create a GitHub Release for the requested tag
- Upload the archives as release assets

The release workflow is separate from CI so public releases happen only when explicitly requested.

## Packaging

Use simple archives so users can download and extract them directly:

- `.tar.gz` for Linux and macOS
- `.zip` for Windows

Asset names should include the project name, version, and platform so they are self-explanatory.

## Testing And Verification

README verification:

- Commands shown in the README should match the actual CLI and config file behavior already implemented in the repo.

CI verification:

- The workflow should run the same test command already used locally: `cargo test -- --test-threads=1`
- The workflow should also run `cargo build --release`

Release verification:

- The workflow should produce one asset per release target
- The workflow should create a GitHub Release on manual dispatch
- The workflow should create the requested tag automatically when needed

## Tradeoffs

Two workflows are intentionally used instead of one:

- CI remains fast and automatic on every push
- Release publishing remains explicit and manual
- The release workflow can evolve independently without affecting routine validation
