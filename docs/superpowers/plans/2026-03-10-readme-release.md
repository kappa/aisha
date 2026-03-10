# README And Release Automation Implementation Plan

> **For agentic workers:** REQUIRED: Use superpowers:subagent-driven-development (if subagents available) or superpowers:executing-plans to implement this plan. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add a user-facing README plus GitHub Actions workflows that validate the project on every push and publish downloadable release binaries on manual trigger.

**Architecture:** Keep the product code unchanged and add supporting project assets around it. The README documents how to configure and run `aisha`, while GitHub Actions is split into a continuous integration workflow (`ci.yml`) and a manual release workflow (`release.yml`) so validation is automatic but publishing remains explicit.

**Tech Stack:** Markdown, GitHub Actions YAML, Rust toolchain setup via `dtolnay/rust-toolchain`, GitHub CLI-compatible release actions

---

## File Structure

- Create: `README.md` — project overview, configuration, real usage example, and release-download guidance
- Create: `.github/workflows/ci.yml` — push/PR validation workflow running tests and release build
- Create: `.github/workflows/release.yml` — manual release workflow building and uploading platform binaries

---

## Chunk 1: README

### Task 1: Add project README

**Files:**
- Create: `README.md`

- [ ] **Step 1: Write the README**

Create `README.md` with:

```markdown
# aisha

`aisha` is a Unix-style script interpreter that lets you write executable scripts in plain human language and run them through an LLM with tool access.

## Configuration

Create `~/.aisharc`:

```toml
model = "claude-sonnet-4-6"
api_key = "your-anthropic-key-here"
```

`aisha` also reads `ANTHROPIC_API_KEY` if you prefer an environment variable.

## Real Usage Example

Create a script:

```bash
cat > hello.aisha <<'EOF'
#!/usr/bin/aisha
Print the current date and the number of files in /tmp.
EOF
chmod +x hello.aisha
./hello.aisha
```

You can also invoke it directly:

```bash
aisha hello.aisha
```

## Piped Input Example

```bash
cat > upper.aisha <<'EOF'
#!/usr/bin/aisha
Read lines from stdin and print them in uppercase.
EOF
chmod +x upper.aisha
echo "hello world" | aisha upper.aisha
```

## Forwarded Arguments Example

```bash
cat > greet.aisha <<'EOF'
#!/usr/bin/aisha
Greet the person whose name is passed as the first argument.
EOF
chmod +x greet.aisha
aisha greet.aisha Alex
```

## Dry Run

To inspect the generated system prompt without calling the API:

```bash
aisha hello.aisha --dry-run
```

## Downloads

Prebuilt binaries are published on the GitHub Releases page.

      - Linux x86_64 users should download the `linux-x86_64` asset
      - Linux ARM64 users should download the `linux-aarch64` asset
      - Windows users should download the `windows-x86_64` asset
      - Older Intel Mac users should download the `macos-x86_64` asset
      - Apple Silicon Mac users should download the `macos-aarch64` asset
```

- [ ] **Step 2: Verify the README content matches the current CLI**

Run:

```bash
sed -n '1,220p' README.md
```

Expected:

- Examples use the current `aisha` CLI shape
- Config file example matches supported `~/.aisharc` fields
- Download guidance lists all five release targets

- [ ] **Step 3: Commit**

```bash
git add README.md
git commit -m "docs: add user-facing readme"
```

---

## Chunk 2: Continuous Integration Workflow

### Task 2: Add push/PR CI workflow

**Files:**
- Create: `.github/workflows/ci.yml`

- [ ] **Step 1: Create the workflow directory**

```bash
mkdir -p .github/workflows
```

- [ ] **Step 2: Write the CI workflow**

Create `.github/workflows/ci.yml`:

```yaml
name: CI

on:
  push:
  pull_request:

jobs:
  test:
    runs-on: ubuntu-latest

    steps:
      - name: Check out repository
        uses: actions/checkout@v4

      - name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@stable

      - name: Cache cargo registry and build outputs
        uses: Swatinem/rust-cache@v2

      - name: Run test suite
        run: cargo test -- --test-threads=1

      - name: Verify release build
        run: cargo build --release
```

- [ ] **Step 3: Validate the workflow syntax**

Run:

```bash
python - <<'PY'
import yaml, pathlib
print(yaml.safe_load(pathlib.Path('.github/workflows/ci.yml').read_text())['name'])
PY
```

Expected:

- Prints `CI`

- [ ] **Step 4: Commit**

```bash
git add .github/workflows/ci.yml
git commit -m "ci: add push and pull request validation workflow"
```

---

## Chunk 3: Manual Release Workflow

### Task 3: Add manual release publishing workflow

**Files:**
- Create: `.github/workflows/release.yml`

- [ ] **Step 1: Write the release workflow**

Create `.github/workflows/release.yml`:

```yaml
name: Release

on:
  workflow_dispatch:
    inputs:
      version:
        description: Release tag to publish (for example v0.1.0)
        required: true
        type: string

permissions:
  contents: write

jobs:
  create_tag:
    runs-on: ubuntu-latest
    outputs:
      version: ${{ steps.version.outputs.value }}

    steps:
      - name: Check out repository
        uses: actions/checkout@v4
        with:
          fetch-depth: 0

      - name: Normalize version
        id: version
        run: |
          echo "value=${{ github.event.inputs.version }}" >> "$GITHUB_OUTPUT"

      - name: Create tag if missing
        env:
          VERSION: ${{ steps.version.outputs.value }}
        run: |
          git fetch --tags
          if git rev-parse "$VERSION" >/dev/null 2>&1; then
            echo "Tag $VERSION already exists"
          else
            git tag "$VERSION" "${GITHUB_SHA}"
            git push origin "$VERSION"
          fi

  build:
    needs: create_tag
    strategy:
      fail-fast: false
      matrix:
        include:
          - os: ubuntu-latest
            target: x86_64-unknown-linux-gnu
            asset_name: aisha-${{ needs.create_tag.outputs.version }}-linux-x86_64.tar.gz
            binary_name: aisha
          - os: ubuntu-24.04-arm
            target: aarch64-unknown-linux-gnu
            asset_name: aisha-${{ needs.create_tag.outputs.version }}-linux-aarch64.tar.gz
            binary_name: aisha
          - os: macos-13
            target: x86_64-apple-darwin
            asset_name: aisha-${{ needs.create_tag.outputs.version }}-macos-x86_64.tar.gz
            binary_name: aisha
          - os: macos-latest
            target: aarch64-apple-darwin
            asset_name: aisha-${{ needs.create_tag.outputs.version }}-macos-aarch64.tar.gz
            binary_name: aisha
          - os: windows-latest
            target: x86_64-pc-windows-msvc
            asset_name: aisha-${{ needs.create_tag.outputs.version }}-windows-x86_64.zip
            binary_name: aisha.exe

    runs-on: ${{ matrix.os }}

    steps:
      - name: Check out repository
        uses: actions/checkout@v4
        with:
          ref: ${{ needs.create_tag.outputs.version }}

      - name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}

      - name: Cache cargo registry and build outputs
        uses: Swatinem/rust-cache@v2

      - name: Build release binary
        run: cargo build --release --target ${{ matrix.target }}

      - name: Package Unix binary
        if: runner.os != 'Windows'
        env:
          ASSET_NAME: ${{ matrix.asset_name }}
          BINARY_NAME: ${{ matrix.binary_name }}
          TARGET: ${{ matrix.target }}
        run: |
          mkdir -p dist
          cp "target/$TARGET/release/$BINARY_NAME" dist/$BINARY_NAME
          tar -czf "$ASSET_NAME" -C dist "$BINARY_NAME"

      - name: Package Windows binary
        if: runner.os == 'Windows'
        shell: pwsh
        env:
          ASSET_NAME: ${{ matrix.asset_name }}
          BINARY_NAME: ${{ matrix.binary_name }}
          TARGET: ${{ matrix.target }}
        run: |
          New-Item -ItemType Directory -Force -Path dist | Out-Null
          Copy-Item "target/$env:TARGET/release/$env:BINARY_NAME" "dist/$env:BINARY_NAME"
          Compress-Archive -Path "dist/$env:BINARY_NAME" -DestinationPath "$env:ASSET_NAME"

      - name: Upload packaged asset
        uses: actions/upload-artifact@v4
        with:
          name: ${{ matrix.asset_name }}
          path: ${{ matrix.asset_name }}

  publish:
    needs: [create_tag, build]
    runs-on: ubuntu-latest

    steps:
      - name: Download packaged assets
        uses: actions/download-artifact@v4
        with:
          path: release-assets
          merge-multiple: true

      - name: Create GitHub release
        uses: softprops/action-gh-release@v2
        with:
          tag_name: ${{ needs.create_tag.outputs.version }}
          generate_release_notes: true
          files: release-assets/*
```

- [ ] **Step 2: Validate the workflow syntax**

Run:

```bash
python - <<'PY'
import yaml, pathlib
print(yaml.safe_load(pathlib.Path('.github/workflows/release.yml').read_text())['name'])
PY
```

Expected:

- Prints `Release`

- [ ] **Step 3: Review the release workflow for target coverage**

Run:

```bash
rg -n "target:|asset_name:" .github/workflows/release.yml
```

Expected:

- Linux x86_64 target present
- Linux aarch64 target present
- macOS x86_64 target present
- macOS aarch64 target present
- Windows x86_64 target present

- [ ] **Step 4: Commit**

```bash
git add .github/workflows/release.yml
git commit -m "ci: add manual release publishing workflow"
```

---

## Chunk 4: Final Verification

### Task 4: Verify local documentation and workflow files

**Files:**
- Verify: `README.md`
- Verify: `.github/workflows/ci.yml`
- Verify: `.github/workflows/release.yml`

- [ ] **Step 1: Run the project test suite**

```bash
cargo test -- --test-threads=1
```

Expected:

- All tests PASS

- [ ] **Step 2: Re-check both workflow files**

Run:

```bash
python - <<'PY'
import yaml, pathlib
for path in ['.github/workflows/ci.yml', '.github/workflows/release.yml']:
    data = yaml.safe_load(pathlib.Path(path).read_text())
    print(path, data['name'])
PY
```

Expected:

- Prints both workflow file paths with names `CI` and `Release`

- [ ] **Step 3: Inspect git status**

```bash
git status --short
```

Expected:

- Clean working tree
