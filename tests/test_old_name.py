"""Arara was called Poopterm. The old name stays only where something outside
this repository depends on it, and each such place is listed here."""
import re
import subprocess
import unittest
from fnmatch import fnmatch
from pathlib import Path

ROOT = Path(__file__).parents[1]
OLD = re.compile('poop', re.IGNORECASE)

ABI = ('the iOS command interface: published packages export `poopterm_entry`, and their sources '
       'include these headers and use these names')
BUNDLE = 'a new bundle ID is a new app to Apple: people would lose their configuration, packages and SSH host key'
READ = 'read, or checked, so that what an older version left keeps working'
PACKAGES = 'what package managers follow from the old package to the new one'
TESTS = 'checks one of the above'

# (paths, what they may hold, why). A path is a glob whose `*` crosses `/`.
ALLOWED = [
    ('CHANGELOG.md', r'.*', 'history'),
    ('docs/screenshots/*.png', r'(?:after|before|bevel|flat)-poop', 'pull requests link to these files'),
    ('docs/screenshots/README.md', r'`poop`', 'explains those file names'),
    ('assets/font.ttf', r'.*', 'the bytes of a font'),
    ('fuzz/corpus/font/bundled', r'.*', 'the bytes of a font'),

    ('ios/*', r'_?poopterm_\w+|-?D?_?POOPTERM_\w+|t?poop_\w+|POOP_\w+|poopcommand|_poopterm\.h', ABI),
    ('src/sys/*', r'_?poopterm_\w+|POOPTERM_(?:TTY_\*|NO_ERR_H|DEV_TTY)', ABI),
    ('src/jit/*', r'_?poopterm_entry', ABI),
    ('src/inproc/native.rs', r'poopterm_entry', ABI),
    ('docs/unsafe.md', r'poopterm_\w+|POOPTERM_TTY_\*', ABI),
    ('docs/proposals/*.md', r'poopterm_\w+', ABI),
    ('tests/test_tcc_patch.py', r'poopterm_\w+|POOPTERM_RUNTIME_SOURCES', TESTS),
    ('tests/test_cpufetch_patch.py', r'poop_\w+', TESTS),

    ('ios/*', r'labs\.poopterm\.(?:ios|command)', BUNDLE),
    ('Formula/arara.rb', r'labs\.poopterm\.app', BUNDLE),
    ('src/mac_install.rs', r'labs\.poopterm\.app', BUNDLE),
    ('tests/test_formula.py', r'labs\.poopterm\.app', TESTS),
    ('tests/mac_app.rs', r'labs\.poopterm\.app', TESTS),
    ('src/jit/tests.rs', r'labs\.poopterm', TESTS),

    ('src/variables.rs', r'POOPTERM_', READ),
    ('src/user_dirs.rs', r'poopterm(?:-state|-cache)?|Poopterm', READ),
    ('src/config.rs', r'# Poopterm configuration|directories still called `poopterm`', READ),
    ('shell-integration/released/*', r'.*', 'the scripts as 26.12.5 printed them, which people have in their startup files'),
    ('shell-integration/*', r'__POOPTERM_INTEGRATION_LOADED|_?_poopterm_(?:precmd|prompt|before\w*)', READ),
    ('shell-integration/*', r'POOPTERM_SSH_KEEP_TERM|xterm-poopterm', READ),
    ('terminfo/arara.terminfo', r'\|xterm-poopterm\|poopterm\|', READ),
    ('src/terminfo.rs', r'(?:xterm-)?poopterm', TESTS),
    ('src/variables_tests.rs', r'POOPTERM_\w*', TESTS),
    ('src/user_dirs_tests.rs', r'[Pp]oopterm', TESTS),
    ('src/config_dirs_tests.rs', r'[Pp]oopterm', TESTS),
    ('src/files_and_folders_tests.rs', r'"poopterm"', TESTS),
    ('src/theme_arara_tests.rs', r'"poop\\?"', TESTS),
    ('src/inproc/tests.rs', r'POOPTERM_PKG_SOURCE|Library/poopterm', TESTS),
    ('src/shell_integration/released_tests.rs', r'_*poopterm\w*|_*POOPTERM_\w+', TESTS),

    ('formula_renames.json', r'poopterm', PACKAGES),
    ('flake.nix', r'poopterm', PACKAGES),
    ('packaging/arch/PKGBUILD', r'poopterm', PACKAGES),
    ('scripts/package-*.sh', r'[Pp]oopterm', PACKAGES),
    ('scripts/release.*', r'poopterm', PACKAGES),
    ('.github/workflows/ci.yml', r'dist/poopterm_\*\.deb', PACKAGES),
    ('scripts/install.sh', r'[Pp]oopterm', 'removes what an older version installed'),
    ('AGENTS.md', r'`poopterm`', PACKAGES),
    ('README.md', r'\bPoopterm\b', 'tells people how to remove it'),
    ('docs/configuration.md', r'\b(?:poopterm|xterm-poopterm|Poopterm|POOPTERM_\w+)\b|"poop"|poopterm-to-arara', 'tells people what the rename means for them'),
    ('docs/configuration.md', r'/pooplabs-apt-repo/', 'the old address of the package feed, to be removed'),
    ('tests/test_formula.py', r'poopterm', TESTS),
    ('tests/test_nix_flake.py', r'poopterm', TESTS),
    ('tests/test_pkgbuild.py', r'poopterm', TESTS),
    ('tests/test_package_*.py', r'poopterm\w*', TESTS),
    ('tests/test_release*.py', r'poopterm', TESTS),
    ('tests/test_ci_workflow.py', r'poopterm', TESTS),
    ('tests/test_install.py', r'poopterm\w*', TESTS),
    ('tests/test_migrate.py', r'[Pp]oopterm\w*', TESTS),
    ('tests/test_repository_urls.py', r'poopterm(?:-labs)?|poopware-laboratories|pooplabs-apt-repo', TESTS),
    ('tests/test_old_name.py', r'.*', 'this list'),
]


def left_over(path, text, allowed):
    """The parts of `text`, in the file `path`, that hold the old name where
    no entry of `allowed` covers it; and the entries that covered some."""
    entries = [(number, re.compile(pattern)) for number, (paths, pattern, _) in enumerate(allowed) if fnmatch(path, paths)]
    found, used = [], set()
    for line in text.splitlines():
        if not OLD.search(line):
            continue
        spans = [(match.span(), number) for number, pattern in entries for match in pattern.finditer(line)
                 if OLD.search(match[0])]
        for name in OLD.finditer(line):
            covering = {number for (start, end), number in spans if start <= name.start() and name.end() <= end}
            used |= covering
            if not covering:
                found.append(line.strip())
                break
    return found, used


class OldName(unittest.TestCase):
    maxDiff = None

    @classmethod
    def setUpClass(cls):
        listed = subprocess.run(['git', 'ls-files', '-z'], cwd=ROOT, capture_output=True, text=True, check=True).stdout
        cls.found, cls.used = [], set()
        for path in listed.split('\0')[:-1]:
            file = ROOT / path
            # A deleted file is listed until it is staged; submodules are none of ours.
            if not file.is_file():
                continue
            # The name of the file counts as its first line.
            text = f"{path}\n{file.read_bytes().decode('utf-8', 'replace')}"
            found, used = left_over(path, text, ALLOWED)
            cls.found += [f'{path}: {line[:120]}' for line in found]
            cls.used |= used

    def test_the_old_name_is_only_where_something_depends_on_it(self):
        # Keep a new one only for compatibility, and say why in ALLOWED.
        self.assertEqual(self.found, [])

    def test_every_exception_is_still_needed(self):
        self.assertEqual([ALLOWED[number][:2] for number in range(len(ALLOWED)) if number not in self.used], [])


class LeftOver(unittest.TestCase):
    LIST = (('src/*', r'poopterm_entry', 'x'), ('a.md', r'`poopterm`', 'x'))

    def check(self, path, text):
        return left_over(path, text, self.LIST)

    def test_any_spelling_counts(self):
        for text in ['Poopterm', 'POOPTERM_X', 'xterm-poopterm', 'poopsh', 'a poop-colored one']:
            self.assertEqual(self.check('b.md', f'fine\n  {text}\n'), ([text], set()))
        self.assertEqual(self.check('b.md', 'Arara, poo and op\n'), ([], set()))

    def test_an_exception_covers_its_own_files_and_words_only(self):
        self.assertEqual(self.check('src/sys/dl.rs', 'c"poopterm_entry"'), ([], {0}))
        self.assertEqual(self.check('docs/x.md', 'poopterm_entry'), (['poopterm_entry'], set()))
        self.assertEqual(self.check('src/dl.rs', 'poopterm_other'), (['poopterm_other'], set()))

    def test_one_allowed_word_does_not_excuse_the_rest_of_its_line(self):
        line = '`poopterm` is what Poopterm was'
        self.assertEqual(self.check('a.md', line), ([line], {1}))


if __name__ == '__main__':
    unittest.main()
