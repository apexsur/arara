"""The Debian packages: what they hold, and how apt gets from `poopterm` to `arara`."""
import os
import shutil
import subprocess
import tempfile
import tomllib
import unittest
from pathlib import Path

ROOT = Path(__file__).parents[1]
VERSION = '26.12.7'


@unittest.skipUnless(shutil.which('dpkg-deb') and shutil.which('tic'), 'needs dpkg and tic')
class Package(unittest.TestCase):
    """Built in a copy of the repository's files, so `dist/` is its own."""

    @classmethod
    def setUpClass(cls):
        temp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(temp.cleanup)
        cls.root = Path(temp.name)
        for name in ['scripts', 'assets', 'packaging', 'terminfo']:
            shutil.copytree(ROOT / name, cls.root / name)
        for name in ['LICENSE', 'THIRD_PARTY_NOTICES', 'Cargo.toml']:
            shutil.copy(ROOT / name, cls.root)
        binary = cls.root / 'ara'
        binary.write_text(f'#!/bin/sh\necho "arara {VERSION}"\n')
        binary.chmod(0o755)
        # The stand-in binary needs no libraries for the real one to list.
        tools = cls.root / 'tools'
        tools.mkdir()
        (tools / 'dpkg-shlibdeps').write_text('#!/bin/sh\necho "shlibs:Depends=libc6 (>= 2.35)"\n')
        (tools / 'dpkg-shlibdeps').chmod(0o755)
        cls.tools = tools
        cls.arch = subprocess.check_output(['dpkg', '--print-architecture'], text=True).strip()
        cls.arara = cls.root / f'dist/arara_{VERSION}-1_{cls.arch}.deb'
        cls.poopterm = cls.root / f'dist/poopterm_{VERSION}-1_all.deb'
        cls.build()

    @classmethod
    def build(cls):
        result = subprocess.run(['bash', 'scripts/package-deb.sh', 'ara'], cwd=cls.root, capture_output=True, text=True,
                                check=False, env=dict(os.environ, PATH=f"{cls.tools}:{os.environ['PATH']}"))
        if result.returncode:
            raise AssertionError(result.stdout + result.stderr)

    def field(self, package, name):
        return subprocess.check_output(['dpkg-deb', '-f', str(package), name], text=True).strip()

    def files(self, package):
        listing = subprocess.check_output(['dpkg-deb', '-c', str(package)], text=True)
        return {line.split()[5].removeprefix('.') for line in listing.splitlines() if not line.startswith('d')}

    def test_the_package_installs_the_command_and_both_terminfo_names(self):
        self.assertEqual(self.field(self.arara, 'Package'), 'arara')
        files = self.files(self.arara)
        self.assertIn('/usr/bin/ara', files)
        self.assertIn('/usr/share/doc/arara/copyright', files)
        for name in ['x/xterm-arara', 'x/xterm-poopterm']:
            self.assertIn(f'/usr/share/terminfo/{name}', files)
        # TeX Live's, and the one from before the rename.
        for other in ['/usr/bin/arara', '/usr/bin/poopterm']:
            self.assertNotIn(other, files)

    def test_it_takes_over_the_files_of_the_old_package(self):
        # Until a release notes the first version, it is the one being built.
        metadata = tomllib.loads((ROOT / 'Cargo.toml').read_text())['package']['metadata']['arara']
        bound = f"poopterm (<< {metadata.get('first-version', VERSION)})"
        self.assertEqual(self.field(self.arara, 'Breaks'), bound)
        self.assertEqual(self.field(self.arara, 'Replaces'), bound)

    def test_a_later_version_still_names_the_first_one(self):
        # Else installing arara_26.12.7 alone would break an installed
        # transitional poopterm 26.12.6, and dpkg would refuse.
        manifest = self.root / 'Cargo.toml'
        before = manifest.read_text()
        self.addCleanup(self.build)
        self.addCleanup(manifest.write_text, before)
        kept = ''.join(line for line in before.splitlines(True) if not line.startswith('first-version'))
        manifest.write_text(kept.replace('\ncodename = ', '\nfirst-version = "26.12.6"\ncodename = ', 1))
        self.build()
        self.assertEqual(self.field(self.arara, 'Breaks'), 'poopterm (<< 26.12.6)')
        self.assertEqual(self.field(self.arara, 'Replaces'), 'poopterm (<< 26.12.6)')
        self.assertFalse(self.breaks('26.12.6-1', '26.12.6'))
        self.assertTrue(self.breaks('26.12.5-1', '26.12.6'))

    @staticmethod
    def breaks(installed, bound):
        return subprocess.run(['dpkg', '--compare-versions', installed, 'lt', bound], check=False).returncode == 0

    def test_it_conflicts_with_the_other_package_that_has_an_ara(self):
        # ARA Records Ansible, /usr/bin/ara in Ubuntu 24.04.
        self.assertEqual(self.field(self.arara, 'Conflicts'), 'python3-ara')

    def test_the_old_name_is_an_empty_package_that_brings_the_new_one(self):
        self.assertEqual(self.field(self.poopterm, 'Package'), 'poopterm')
        self.assertEqual(self.field(self.poopterm, 'Version'), self.field(self.arara, 'Version'))
        self.assertEqual(self.field(self.poopterm, 'Architecture'), 'all')
        self.assertEqual(self.field(self.poopterm, 'Depends'), 'arara')
        # What lets apt's autoremove and people see it can go.
        self.assertEqual(self.field(self.poopterm, 'Section'), 'oldlibs')
        self.assertIn('transitional', self.field(self.poopterm, 'Description'))
        self.assertEqual(self.files(self.poopterm), {'/usr/share/doc/poopterm/copyright'})

    def test_the_new_package_does_not_break_the_transitional_one(self):
        bound = self.field(self.arara, 'Breaks').removeprefix('poopterm (<< ').removesuffix(')')
        self.assertFalse(self.breaks(self.field(self.poopterm, 'Version'), bound))

    def test_older_packages_in_dist_are_replaced(self):
        stale = [self.root / 'dist' / name for name in ['arara_0.0.1-1_amd64.deb', 'poopterm_0.0.1-1_all.deb']]
        for path in stale:
            path.write_bytes(b'stale')
        self.build()
        self.assertEqual(sorted((self.root / 'dist').iterdir()), sorted([self.arara, self.poopterm]))


if __name__ == '__main__':
    unittest.main()
