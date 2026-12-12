#!/usr/bin/env python3
import os
import subprocess
import re

VALID_TAGS = re.compile('^(?P<version>4.+)-stable$')

def patches_for_version(version):
    parts = version.split('.')
    major = int(parts[0])
    minor = int(parts[1])
    patch = int(parts[2]) if len(parts) > 2 else 0

    patches = []

    if major == 4:
        if minor == 0:
            patches.append('pre-4.1')

        elif minor == 1 and patch < 4:
            patches.append('pre-4.1.4')

    return patches

def main():
    if os.path.exists('.git'):
        print('.git already present, fetching')
        subprocess.run(['git', 'fetch', '--tags'], check=True)

    else:
        print('cloning godot')
        subprocess.run(['git', 'clone', '--bare', 'git@github.com:godotengine/godot', '.git'], check=True)

    # clone all the 4.x stable versions as worktrees
    process = subprocess.run(['git', 'tag'], check=True, text=True, capture_output=True)
    base_path = os.path.dirname(os.path.realpath(__file__))

    for tag in process.stdout.split('\n'):
        tag = tag.strip()
        tag_match = VALID_TAGS.match(tag)

        if not tag_match:
            continue

        version = tag_match.group('version')

        if not os.path.exists(tag):
            # checkout the worktree
            subprocess.run(['git', 'worktree', 'add' ,'-fd', '--', tag, tag], check=True)

        else:
            # revert the worktree to the tag
            subprocess.run(['git', '-C', tag, 'reset', '--hard', tag], check=True)

        # apply patches
        patches = patches_for_version(version)

        for patch in patches:
            patch_path = os.path.join('patches', f'{patch}.patch')
            print(f'applying {patch_path} to {tag}')
            subprocess.run(['git', '-C', tag, 'apply', os.path.join(base_path, patch_path)], check=True)

if __name__ == '__main__':
    main()