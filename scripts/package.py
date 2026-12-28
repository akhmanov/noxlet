"""Build a local, native Noxlet archive. Run from the checkout root."""

import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile


def output(*args):
    return subprocess.check_output(args, text=True).strip()


def notices(crates, linux):
    parts = ["Third-party Rust crates used in this build (including build tools).",
             "Bundled SQLite is in the public domain: https://sqlite.org/copyright.html"]
    for crate in sorted(crates):
        files = [p for p in crate.iterdir() if p.is_file() and
                 p.name.lower().startswith(("license", "copying", "notice", "copyright"))]
        files.extend(p for p in (crate / '.licenses').glob('*') if p.is_file())
        if not any(p.name.lower().startswith(('license', 'copying')) for p in files):
            raise SystemExit(f"No license text for {crate.name}")
        for path in sorted(files):
            text = path.read_text().strip()
            if not text:
                raise SystemExit(f"Empty notice: {path}")
            parts.append(f"--- {crate.name}/{path.relative_to(crate)} ---\n{text}")
    rust = Path(output('rustc', '--print', 'sysroot')) / 'share/doc/rust'
    for path in [rust / 'COPYRIGHT-library.html', *sorted((rust / 'licenses').glob('*.txt'))]:
        parts.append(f'--- Rust standard library: {path.name} ---\n{path.read_text()}')
    if linux:
        parts.append('--- musl libc ---\n' + Path('docs/musl-COPYRIGHT').read_text())
    return ('\n\n'.join(parts) + '\n').encode()


def main():
    host = next(line.split(': ')[1] for line in output('rustc', '-vV').splitlines()
                if line.startswith('host: '))
    linux = host in ('aarch64-alpine-linux-musl', 'x86_64-alpine-linux-musl')
    if not linux and host != 'aarch64-apple-darwin':
        raise SystemExit(f'Unverified build target: {host}')
    cargo_home = Path(os.environ.get('CARGO_HOME', Path.home() / '.cargo')).resolve()
    flags = [f'--remap-path-prefix={Path.cwd()}=noxlet', f'--remap-path-prefix={cargo_home}=cargo']
    if linux:
        flags.append('-Ctarget-feature=+crt-static')
    os.environ['CARGO_ENCODED_RUSTFLAGS'] = '\x1f'.join(flags)
    meta = json.loads(output('cargo', 'metadata', '--locked', '--no-deps', '--format-version', '1'))
    package, = meta['packages']
    version = package['version']
    name = f'noxlet-{version}-{host}'
    crates = set()
    binary = None
    messages = output('cargo', 'build', '--locked', '--release', '--bin', 'noxlet',
                      '--target', host, '--message-format=json-render-diagnostics')
    for line in messages.splitlines():
        item = json.loads(line)
        if item['reason'] != 'compiler-artifact':
            continue
        if item['package_id'] != package['id']:
            crates.add(Path(item['manifest_path']).parent)
        elif item['executable']:
            binary = Path(item['executable'])
    if not binary or not crates or output(binary, '--version') != f'noxlet {version}':
        raise SystemExit('Missing build artifacts or version mismatch')

    files = {'noxlet': binary.read_bytes(), 'LICENSE': Path('LICENSE').read_bytes(),
             'INSTALL.md': Path('docs/install.md').read_bytes(), 'THIRD-PARTY.txt': notices(crates, linux)}
    dist = Path('target/dist')
    dist.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dist) as temp:
        archive = Path(temp) / f'{name}.tar.gz'
        with archive.open('wb') as raw, gzip.GzipFile(filename='', fileobj=raw, mode='wb', mtime=0) as compressed:
            with tarfile.open(fileobj=compressed, mode='w') as tar:
                for filename, data in files.items():
                    info = tarfile.TarInfo(f'{name}/{filename}')
                    info.size = len(data)
                    info.mode = 0o755 if filename == 'noxlet' else 0o644
                    tar.addfile(info, io.BytesIO(data))
        checksum = Path(f'{archive}.sha256')
        checksum.write_text(f'{hashlib.sha256(archive.read_bytes()).hexdigest()}  {archive.name}\n')
        for path in (archive, checksum):
            print(path.replace(dist / path.name))


if __name__ == '__main__':
    main()
