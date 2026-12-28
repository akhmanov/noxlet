#!/bin/sh
# Run on the target platform with an archive and its sibling .sha256 file.
set -eu
archive=${1:?expected a local noxlet archive}
name=${archive##*/}
dir=${name%.tar.gz}
work=$(mktemp -d "${TMPDIR:-/tmp}/noxlet-check.XXXXXXXX")
work=$(cd "$work" && pwd -P)
trap 'rm -rf "$work"' EXIT
cp "$archive" "$archive.sha256" "$work/"
cd "$work"
export HOME="$work/home" NOXLET_HOME="$work/state"
unset NOXLET_CALLER NOXLET_TRUSTED_PROJECT NOXLET_MODEL NOXLET_MAX_WORKERS
verify() {
    if command -v sha256sum >/dev/null; then
        sha256sum -c "$name.sha256"
    else
        shasum -a 256 -c "$name.sha256"
    fi
}
verify
tar -tzf "$name" > members
printf '%s\n' "$dir/noxlet" "$dir/LICENSE" "$dir/INSTALL.md" "$dir/THIRD-PARTY.txt" > expected
cmp expected members
tar -xzf "$name"
grep -q 'MIT License' "$dir/LICENSE"
grep -q 'libsqlite3-sys-' "$dir/THIRD-PARTY.txt"
test -s "$dir/INSTALL.md"
case "$dir" in
    "$("./$dir/noxlet" --version | tr ' ' '-')-"*) ;;
    *) echo "Archive version mismatch" >&2; exit 1 ;;
esac
bin="$HOME/.local/bin"
mkdir -p "$bin" project
install -m 755 "$dir/noxlet" "$bin/noxlet"
export PATH="$bin:$PATH"
cd project
noxlet guide --json > ../guide
python3 -c 'import json; assert json.load(open("../guide"))["guide"].startswith("# ")'
test ! -e "$NOXLET_HOME"
noxlet init
noxlet task 'Draft a welcome message.'
noxlet task list --json > ../queue
python3 -c 'import json
task, = json.load(open("../queue"))["tasks"]
assert (task["id"], task["state"], task["member"]) == ("t1", "queued", "author")'
cd ..
cp -p "$bin/noxlet" saved
printf 'damaged' >> "$name"
if verify >/dev/null 2>&1; then
    echo 'Corrupt archive accepted' >&2
    exit 1
fi
cmp saved "$bin/noxlet"
for source in "$dir/noxlet" saved; do
    install -m 755 "$source" "$bin/noxlet.new"
    mv -f "$bin/noxlet.new" "$bin/noxlet"
    (cd project && noxlet task list --json > ../current && noxlet status --json > ../status)
    cmp queue current
    python3 -c 'import json
status = json.load(open("status"))
assert status["supervisor"] == "stopped" and not status["workers"] and status["tasks"]["queued"] == 1'
done
echo "Verified $name"
