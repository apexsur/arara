"""scripts/safety.sh: what each of its runs hands to cargo, with a stand-in for cargo."""
import json
import os
import re
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).parents[1]
SCRIPT = ROOT / 'scripts/safety.sh'
MODES = ['miri', 'threads', 'address', 'layouts']
# Writes its arguments and the environment it was given, and fails as told.
CARGO = f'''#!{sys.executable}
import json, os, sys
json.dump([sys.argv[1:], dict(os.environ)], open(os.environ['SAFETY_LOG'], 'w'))
sys.exit(int(os.environ.get('SAFETY_EXIT', '0')))
'''


@unittest.skipIf(os.name == 'nt', 'the script is for Unix shells')
class Safety(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = Path(folder.name)
        cargo = self.folder / 'cargo'
        cargo.write_text(CARGO)
        cargo.chmod(0o755)
        self.log = self.folder / 'log'

    def run_script(self, *args, **env):
        kept = {name: value for name, value in os.environ.items() if name not in ('CARGO_TARGET_DIR', 'MIRIFLAGS')}
        path = f'{self.folder}{os.pathsep}{os.environ["PATH"]}'
        # From another folder, as the script finds its own way.
        return subprocess.run(['sh', SCRIPT, *args], cwd=self.folder, capture_output=True, text=True, check=False,
                              env={**kept, 'PATH': path, 'SAFETY_LOG': str(self.log), **env})

    def cargo(self, *args, **env):
        """Cargo's own arguments, the tests' arguments, and its environment."""
        result = self.run_script(*args, **env)
        self.assertEqual(result.returncode, 0, result.stderr)
        given, environment = json.loads(self.log.read_text())
        split = given.index('--')
        return given[:split], given[split + 1:], environment

    def test_each_run_turns_on_its_own_check(self):
        for mode, flag in [('threads', '-Zsanitizer=thread'), ('address', '-Zsanitizer=address'),
                           ('layouts', '-Zrandomize-layout')]:
            cargo, _, _ = self.cargo(mode)
            self.assertEqual(cargo[:2], ['test', '--locked'], mode)
            # For the target alone: build scripts and macros run unchecked.
            self.assertEqual(cargo[cargo.index('--config') + 1],
                             f"target.x86_64-unknown-linux-gnu.rustflags=['{flag}']")
            self.assertEqual(cargo[cargo.index('--target') + 1], 'x86_64-unknown-linux-gnu')
        self.assertIn('-Zbuild-std', self.cargo('threads')[0])

    def test_miri_runs_as_windows_and_builds_no_c(self):
        cargo, tests, environment = self.cargo('miri')
        self.assertEqual(cargo[:2], ['miri', 'test'])
        self.assertEqual(cargo[cargo.index('--target') + 1], 'x86_64-pc-windows-msvc')
        self.assertIn('target.x86_64-pc-windows-msvc.mimalloc.rustc-link-search=[]', cargo)
        self.assertEqual(tests[:2], ['gpu::vk::', 'cpu::'])
        self.assertEqual(environment['MIRIFLAGS'].split(), ['-Zmiri-disable-isolation'])
        _, _, environment = self.cargo('miri', MIRIFLAGS='-Zmiri-tree-borrows')
        self.assertEqual(environment['MIRIFLAGS'].split(), ['-Zmiri-disable-isolation', '-Zmiri-tree-borrows'])

    def test_arguments_go_to_the_tests_in_place_of_the_usual_ones(self):
        for mode in MODES:
            cargo, tests, _ = self.cargo(mode, 'a filter', '--nocapture')
            self.assertEqual(tests[:2], ['a filter', '--nocapture'], mode)
            self.assertNotIn('a filter', cargo)
            self.assertNotIn('pty::', tests)
        # Miri still leaves out what it cannot run.
        self.assertIn('--skip', self.cargo('miri', 'a filter')[1])

    def test_each_run_keeps_its_own_build(self):
        folders = [self.cargo(mode)[2]['CARGO_TARGET_DIR'] for mode in MODES]
        self.assertEqual(folders, [f'target/safety-{mode}' for mode in MODES])
        self.assertEqual(self.cargo('miri', CARGO_TARGET_DIR='/elsewhere')[2]['CARGO_TARGET_DIR'],
                         '/elsewhere/safety-miri')

    def test_no_run_waits_for_debug_info_to_download(self):
        for mode in MODES:
            _, _, environment = self.cargo(mode, DEBUGINFOD_URLS='https://debuginfod.example')
            self.assertEqual(environment['DEBUGINFOD_URLS'], '', mode)

    def test_a_failing_run_fails_the_script(self):
        for mode in MODES:
            self.assertEqual(self.run_script(mode, SAFETY_EXIT='101').returncode, 101, mode)

    def test_an_unknown_run_says_which_there_are(self):
        for args in [(), ('',), ('leaks',), ('--help',)]:
            result = self.run_script(*args)
            self.assertEqual(result.returncode, 2, args)
            self.assertIn('miri|threads|address|layouts', result.stderr)
            self.assertFalse(self.log.exists())

    def test_every_filter_still_names_tests(self):
        # A renamed module would leave its tests out without a word.
        names = [f'{path.relative_to(ROOT / "src").with_suffix("")}'.replace('/', '::') + '::'
                 for path in (ROOT / 'src').rglob('*.rs')]
        names += [f'{name}{test}' for name, path in zip(names[:], (ROOT / 'src').rglob('*.rs'), strict=True)
                  for test in re.findall(r'(?m)^\s*fn (\w+)\(\) \{', path.read_text(encoding='utf-8'))]
        for mode in ['miri', 'threads', 'address']:
            for given in self.cargo(mode)[1]:
                if given != '--skip':
                    self.assertTrue(any(given in name for name in names), f'{mode}: {given}')


class Weekly(unittest.TestCase):
    WORKFLOW = (ROOT / '.github/workflows/safety.yml').read_text()

    def test_the_workflow_does_every_run_the_script_has(self):
        arms = re.findall(r'(?m)^(\w+)\)$', SCRIPT.read_text())
        self.assertEqual(arms, MODES)
        self.assertIn(f'mode: [{", ".join(MODES)}]', self.WORKFLOW)
        self.assertIn('sh scripts/safety.sh ${{ matrix.mode }}', self.WORKFLOW)

    def test_it_runs_weekly_and_when_its_own_files_or_the_compiler_change(self):
        self.assertRegex(self.WORKFLOW, r'cron: "\d+ \d+ \* \* \d"')
        paths = re.search(r'(?m)^    paths:\n((?:      - .*\n)+)', self.WORKFLOW)[1].split('\n')
        paths = [path.removeprefix('      - ') for path in paths if path]
        self.assertEqual(paths, ['.github/workflows/safety.yml', 'rust-toolchain.toml', 'scripts/safety.sh'])
        for path in paths:
            self.assertTrue((ROOT / path).is_file(), path)

    def test_miri_gets_the_components_and_target_it_needs(self):
        self.assertIn('rustup component add miri rust-src', self.WORKFLOW)
        self.assertIn('rustup target add x86_64-pc-windows-msvc', self.WORKFLOW)


if __name__ == '__main__':
    unittest.main()
