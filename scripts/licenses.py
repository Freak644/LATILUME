"""Inventory locked dependencies from the build environment, without downloads."""
import json
from pathlib import Path
import tomllib

base = Path.home() / '.cargo/registry/src'
rows = set()
for project in ['lan', 'desktop/src-tauri']:
    for p in tomllib.loads(Path(project, 'Cargo.lock').read_text())['package']:
        if 'source' not in p:
            continue
        name = p['name'] + '-' + p['version']
        path = next(base.glob('*/' + name + '/Cargo.toml'), None)
        info = tomllib.loads(path.read_text())['package'] if path else {}
        rows.add(('Cargo', name, info.get('license') or info.get('license-file') or 'Review upstream manifest'))

for name, p in json.loads(Path('desktop/package-lock.json').read_text())['packages'].items():
    if name:
        rows.add(('npm', name.split('node_modules/')[-1] + '-' + p['version'], p.get('license', 'Review upstream manifest')))

print('# v1.0.0 dependency inventory\n')
print('Regenerate with python3 scripts/licenses.py after fetching locked crates. Includes build tools and optional platforms. Review unresolved entries before the major gate.\n')
print('Ubuntu runtime packages use their distribution copyright files under /usr/share/doc. Zenity uses GPL-2.0-or-later, Python uses PSF terms and Paramiko uses LGPL terms. GTK and WebKitGTK carry LGPL and component licenses. Android uses platform APIs, the Android Gradle plugin and Kotlin build tooling. JUnit 4.13.2 is an EPL-1.0 test dependency. Test servers are fixture-only.\n')
print('| Source | Package | Declared license or file |\n|---|---|---|')
for row in sorted(rows):
    print('| ' + ' | '.join(row) + ' |')
