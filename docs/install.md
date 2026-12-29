# Install a Noxlet binary locally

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
archive=noxlet-0.1.0-aarch64-apple-darwin.tar.gz
if command -v sha256sum >/dev/null; then
  sha256sum -c "$archive.sha256"
else
  shasum -a 256 -c "$archive.sha256"
fi &&
tar -xzf "$archive" &&
"./${archive%.tar.gz}/noxlet" --version
```

Check that the version matches the filename. For an upgrade, stop each running project's supervisor with the **old** executable first. Keep its verified archive for rollback. The published 0.1.0 uses SQLite schema 16. The development build requires schema 19; use fresh state and retain the previous binary and state for rollback. Back up stopped project state before changing versions. Use a separate `NOXLET_HOME` to test an incompatible version.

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
