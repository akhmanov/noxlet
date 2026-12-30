# Install a Noxlet binary locally

## Upgrading from 0.2.0

Noxlet 0.3.0 uses schema 20 so older supervisors cannot silently ignore working directories or attempt limits. **Only stopped schema 19 queues (0.2.0) can be upgraded in place.** Repeat the steps for each project and home.

1. Stop supervision using the previous executable. Resolve uncertain ownership first. Keep the old binary and configuration and back up the entire stopped state securely, including any saved connections. Do not mix versions on a queue.
2. From the original company root with the correct `NOXLET_HOME`, run the new binary's `noxlet init --upgrade`. It verifies the stopped queue and changes its version without rewriting assignments. No worker starts. Previously queued tasks keep their original project directory and five-minute default.
3. Check `noxlet status`, `noxlet task list` and `noxlet decision` before starting. Previously failed project work may now hold its workspace. Read `noxlet guide` and verify effects before releasing a hold. Compare `noxlet task show ID --verbose` with `noxlet team show MEMBER` to inspect pinned and current time limits.

To roll back, stop the new supervisor and restore the old state backup, configuration and binary together. Do not edit SQLite's version manually. For an independent trial, select a fresh home instead of upgrading.

## Upgrading from 0.1.0

**Stop each project's supervisor with the old executable before upgrading.** Keep that binary, its configuration and a backup of the stopped state. Noxlet 0.3.0 refuses 0.1.0 queues (schema 16). There is no automatic conversion or reset.

1. Select a fresh home, for example `export NOXLET_HOME="$HOME/.noxlet-0.3"`, and use it consistently in each shell.
2. If you used the 0.1.0 starter, remove `permissions: {delegate: [editor], communicate: [editor]}` from `team.author` in `noxlet.yaml`. This keeps both members text-only. `init` preserves existing YAML. Text-only workers cannot hold outbound permissions.
3. If you need delegation, choose a trusted coordinator with `tools: project` and update its instructions to use the member CLI. See `noxlet guide`. JSON in model output is ordinary text. Project tools run as your local user.
4. Run `noxlet config validate` and `noxlet doctor`, then review trust and provider setup again.

To roll back, stop the new supervisor and restore the old executable, configuration and `NOXLET_HOME` together.

## Homebrew

On Apple Silicon, Linux ARM64 or Linux x86-64, the [tap](https://github.com/akhmanov/homebrew-tap) installs the matching prebuilt binary and verifies its SHA-256. No Rust build is needed.

```sh
brew install akhmanov/tap/noxlet
brew test akhmanov/tap/noxlet
```

Stop active supervisors with the old executable before changing versions. Update with `brew upgrade akhmanov/tap/noxlet`. The tap checks for new stable releases daily. To remove the Homebrew copy, use `brew uninstall akhmanov/tap/noxlet`.

If the earlier `--HEAD` installation finished, switch with `brew update`, `brew uninstall akhmanov/tap/noxlet`, then the regular install above. If you cancelled the download, just update Homebrew and run the regular install. A manual copy in `~/.local/bin` can take precedence: check `type -a noxlet` or invoke `"$(brew --prefix)/bin/noxlet"` directly.

For development only, `brew install --HEAD akhmanov/tap/noxlet` compiles the `main` branch and can download hundreds of megabytes of build tools. Use `brew upgrade --fetch-HEAD akhmanov/tap/noxlet` for that installation.

## Prebuilt archives

Open [GitHub Releases](https://github.com/akhmanov/noxlet/releases) and download the `.tar.gz` archive for your system and CPU and its matching `.sha256` file. For a local build, use the same pair from `target/dist/`.

| System | Target in the filename |
| --- | --- |
| macOS, Apple Silicon | `aarch64-apple-darwin` |
| Linux ARM64 | `aarch64-alpine-linux-musl` |
| Linux x86-64 | `x86_64-alpine-linux-musl` |

Check `uname -sm`. Use a trusted source for the archive and its `.sha256` file. A checksum detects accidental changes; it is not a signature. The macOS binary is not notarized. You can also [install from source](https://github.com/akhmanov/noxlet#install-from-source).

## Verify and install

In a new directory containing the archive and matching checksum, set `archive` to its actual filename. Run the following in a shell, replacing the example name as needed. Stop if any command fails.

```sh
archive=noxlet-0.3.0-aarch64-apple-darwin.tar.gz
if command -v sha256sum >/dev/null; then
  sha256sum -c "$archive.sha256"
else
  shasum -a 256 -c "$archive.sha256"
fi &&
tar -xzf "$archive" &&
"./${archive%.tar.gz}/noxlet" --version
```

Check that the version matches the filename. Before replacing the old executable, follow the backup and rollback instructions for [0.2.0](#upgrading-from-020) or [0.1.0](#upgrading-from-010).

```sh
mkdir -p "$HOME/.local/bin" &&
install -m 755 "${archive%.tar.gz}/noxlet" "$HOME/.local/bin/noxlet.new" &&
mv -f "$HOME/.local/bin/noxlet.new" "$HOME/.local/bin/noxlet" &&
export PATH="$HOME/.local/bin:$PATH" &&
noxlet --version
```

Add the `PATH` entry to your shell configuration if needed. No Rust toolchain is required to run this binary. To roll back, stop the supervisor and repeat both blocks with the previous verified archive and matching project state. Replacing the binary does not restore a database.

## Offline smoke check

Run in a new directory outside the extracted archive:

```sh
noxlet init
noxlet team
noxlet task "Draft a welcome message."
noxlet task list
noxlet status
```

Expect `author` as the default recipient, one queued task, a stopped supervisor and zero workers. Running a model requires a separate adapter and provider setup. `noxlet --help` lists the commands.

To uninstall, stop your supervisors and remove only the installed executable. Keep `noxlet.yaml` and the state directory (`$NOXLET_HOME` or `~/.noxlet` by default) if you need your queue or history.
