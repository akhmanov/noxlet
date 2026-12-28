# Install a Noxlet binary locally

## Homebrew on macOS

```sh
brew install --HEAD akhmanov/tap/noxlet
brew test --HEAD akhmanov/tap/noxlet
```

The [tap](https://github.com/akhmanov/homebrew-tap) compiles the development branch with Rust. Update with `brew upgrade --fetch-HEAD akhmanov/tap/noxlet`. Stop active supervisors before changing versions. A manual installation in `~/.local/bin` can take precedence: check `type -a noxlet` or invoke `"$(brew --prefix)/bin/noxlet"` directly. Use `brew uninstall akhmanov/tap/noxlet` to remove the Homebrew installation.

## Prebuilt archives

These are development candidates, not a stable release. Sign in to GitHub and open [Check and build](https://github.com/akhmanov/noxlet/actions/workflows/build.yml?query=branch%3Amain). Choose a successful **push** run on `main` and verify the commit you want. In **Artifacts**, download `noxlet-<target>` for your system and CPU. Unzip the download to get the `.tar.gz` archive and matching `.sha256` file. For a local build, use the same pair from `target/dist/`.

| System | Target in the filename |
| --- | --- |
| macOS, Apple Silicon | `aarch64-apple-darwin` |
| Linux ARM64 | `aarch64-alpine-linux-musl` |
| Linux x86-64 | `x86_64-alpine-linux-musl` |

Check `uname -sm`. Use a trusted source for the archive and its `.sha256` file. A checksum detects accidental changes; it is not a signature. The macOS development build is not notarized. Actions artifacts expire; [install from source](https://github.com/akhmanov/noxlet#install-from-source) if the download is unavailable.

## Verify and install

In a new directory containing the archive and matching checksum, set `archive` to its actual filename. Run the following in a shell, replacing the example name as needed. Stop if any command fails.

```sh
archive=noxlet-0.1.0-dev-aarch64-apple-darwin.tar.gz
if command -v sha256sum >/dev/null; then
  sha256sum -c "$archive.sha256"
else
  shasum -a 256 -c "$archive.sha256"
fi &&
tar -xzf "$archive" &&
"./${archive%.tar.gz}/noxlet" --version
```

Check that the version matches the filename. For an upgrade, stop each running project's supervisor with the **old** executable first. Keep its verified archive for rollback. The current development version uses SQLite schema 16 and refuses incompatible state. Back up stopped project state before changing versions. Use a separate `NOXLET_HOME` to test an incompatible version.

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
