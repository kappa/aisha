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
aisha hello.aisha
```

If you install `aisha` into a directory on your `PATH`, you can also execute the script directly:

```bash
./hello.aisha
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
