from pathlib import Path
import sys
import subprocess

if len(sys.argv) != 2:
    print(f'USAGE: {sys.argv[0]} a..b')
    sys.exit(1)

DIFF_PREFIX = '// DIFF: '

# gdpatch/scripts/collect_diffs.py -> gdpatch
base_path = Path(__file__).resolve().parent.parent
gdpatch_godot_path = base_path / 'crates' / 'gdpatch-godot' / 'src'
files_to_check = set()

for path in gdpatch_godot_path.rglob('*.rs'):
    with open(path, 'r') as f:
        for line in f:
            if not line.startswith(DIFF_PREFIX):
                continue

            new_files_to_check = line.removeprefix(DIFF_PREFIX).rstrip().split(' ')
            files_to_check |= set(new_files_to_check)

revisions = sys.argv[1]
subprocess.run(['git', '--no-pager', 'diff', '--name-status', revisions, '--', *files_to_check], stdin=subprocess.DEVNULL)