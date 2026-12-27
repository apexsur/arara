"""Every file we ship names the repository where it lives now.

The repository moved from poopterm-labs to poopware-laboratories, then to
apexsur. GitHub redirects old repository links, but not GitHub Pages, and
packages keep whatever homepage they were built with.
"""
import re
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).parents[1]
HOME = 'https://github.com/apexsur/arara'
OWNER = r'(?:poopterm-labs|poopware-laboratories)'
OLD = re.compile(rf'github(?:usercontent)?\.com/{OWNER}/|{OWNER}\.github\.io|--repo {OWNER}/|github:{OWNER}/'
                 # Its names between the owners' move and the rename to Arara.
                 r'|apexsur/(?:poopterm|pica|pooplabs-apt-repo)\b')


def text(path):
    return (ROOT / path).read_text()


class Urls(unittest.TestCase):
    def test_no_tracked_file_points_at_the_old_owner(self):
        files = subprocess.run(
            ['git', 'ls-files'], cwd=ROOT, capture_output=True, text=True, check=True
        ).stdout.split()
        # The changelog records history; this file names the old owners on purpose.
        skip = {'CHANGELOG.md', 'tests/test_repository_urls.py'}
        stale = []
        for path in files:
            if path in skip or not (ROOT / path).is_file():
                continue
            try:
                lines = text(path).splitlines()
            except UnicodeDecodeError:
                continue
            stale += [f'{path}:{n}' for n, line in enumerate(lines, 1) if OLD.search(line)]
        self.assertEqual(stale, [])

    def test_every_old_address_is_recognized(self):
        for old in ['https://github.com/poopterm-labs/x', 'https://github.com/poopware-laboratories/poopterm/releases',
                    'https://poopware-laboratories.github.io/pooplabs-apt-repo/', 'github:poopware-laboratories/poopterm',
                    'https://raw.githubusercontent.com/poopware-laboratories/poopterm/main/x', 'apexsur/poopterm',
                    'gh attestation verify x --repo poopware-laboratories/poopterm', 'https://github.com/apexsur/pica/releases']:
            self.assertRegex(old, OLD)
        for current in [HOME, 'https://apexsur.github.io/packages/#moving', 'github:apexsur/arara', 'apexsur/packages']:
            self.assertNotRegex(current, OLD)

    def test_packages_name_the_repository_as_their_homepage(self):
        deb = re.findall(r'(?m)^Homepage: (.*)$', text('scripts/package-deb.sh'))
        self.assertEqual(deb, [HOME] * 3, 'the source, the package and the transitional one')
        self.assertEqual(re.findall(r'(?m)^URL: (.*)$', text('scripts/package-rpm.sh')), [HOME])

    def test_the_formula_builds_from_the_repository(self):
        formula = text('Formula/arara.rb')
        self.assertIn(f'homepage "{HOME}"', formula)
        self.assertIn(f'url "{HOME}.git",', formula)


if __name__ == '__main__':
    unittest.main()
