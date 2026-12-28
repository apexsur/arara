"""`make migrate`: takes away what Arara installed when it was called
Poopterm, and nothing else."""
import os
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).parents[1]
SCRIPT = ROOT / 'scripts/install.sh'
SIZES = ['16x16', '32x32', '48x48', '64x64', '128x128', '256x256', '512x512']
DATA = ['applications/poopterm.desktop', 'icons/hicolor/scalable/apps/poopterm.svg',
        *[f'icons/hicolor/{size}/apps/poopterm.png' for size in SIZES]]
# Everything the script and make call: the host's other programs, an `ara` or
# `poopterm` of its own above all, must not be found.
TOOLS = ['sh', 'make', 'cat', 'chmod', 'cp', 'dirname', 'find', 'grep', 'head', 'install', 'mkdir', 'mktemp', 'rm',
         'sed', 'sort', 'tr']
ENTRIES = ['x/xterm-poopterm', 'p/poopterm', '78/xterm-poopterm', '70/poopterm']


class Host(unittest.TestCase):
    """A prefix and a home directory of our own, and none of the host's tools
    that would answer for the real ones."""

    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.root)
        # A space, since a home directory may have one.
        self.home = self.root / 'my home'
        self.prefix = self.root / 'prefix'
        self.tools = self.root / 'tools'
        for directory in [self.home, self.prefix / 'bin', self.tools]:
            directory.mkdir(parents=True)
        self.write(self.prefix / 'bin/ara')
        (self.prefix / 'bin/ara').chmod(0o755)
        for name in TOOLS:
            (self.tools / name).symlink_to(shutil.which(name))
        for name in ['pgrep', 'pacman', 'dpkg', 'rpm', 'infocmp']:
            self.tool(name, 'exit 1')
        for name in ['update-desktop-database', 'gtk-update-icon-cache']:
            self.tool(name, 'exit 0')
        self.tool('uname', 'echo Linux')

    def tool(self, name, script):
        # Not through a link, into the host's.
        (self.tools / name).unlink(missing_ok=True)
        (self.tools / name).write_text(f'#!/bin/sh\n{script}\n')
        (self.tools / name).chmod(0o755)

    def write(self, *paths, text='x'):
        for path in paths:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text)

    def files(self, directory=None):
        directory = directory or self.root
        return sorted(str(path.relative_to(directory)) for path in directory.rglob('*')
                      if (path.is_symlink() or not path.is_dir()) and self.tools not in path.parents)

    def script(self, *args, status=0, **env):
        environment = {'PATH': str(self.tools), 'HOME': str(self.home), 'TERM': 'xterm-arara',
                       'PREFIX': str(self.prefix), 'ARARA_BIN': str(self.prefix / 'bin/ara'), **env}
        result = subprocess.run(['sh', str(SCRIPT), *args], env=environment, capture_output=True, text=True,
                                check=False, stdin=subprocess.DEVNULL)
        self.assertEqual(result.returncode, status, result.stdout + result.stderr)
        return result.stdout + result.stderr

    def migrate(self, **options):
        return self.script('--migrate', **options)


class Migrate(Host):
    def test_everything_the_old_installer_put_in_the_prefix_goes(self):
        old = [self.prefix / 'bin/poopterm', *[self.prefix / 'share' / name for name in DATA],
               *[self.prefix / 'share/terminfo' / name for name in ENTRIES]]
        kept = ['bin/ara', 'bin/arara', 'bin/pooptermctl', 'share/applications/arara.desktop',
                'share/applications/my-poopterm.desktop', 'share/terminfo/x/xterm-arara', 'share/terminfo/p/pcansi']
        self.write(*old, *[self.prefix / name for name in kept])
        output = self.migrate()
        self.assertEqual(self.files(self.prefix), sorted(kept))
        for path in old:
            self.assertIn(f'{path}\n', output)

    def test_the_first_installers_files_in_the_home_directory_go_too(self):
        data = self.root / 'data'
        self.write(self.home / '.local/bin/poopterm', *[self.home / '.local/share' / name for name in DATA],
                   self.home / '.local/share/terminfo/x/xterm-poopterm', self.home / '.terminfo/p/poopterm')
        self.migrate()
        self.assertEqual(self.files(self.home), [])
        # It followed XDG_DATA_HOME, which had to be absolute.
        self.write(*[data / name for name in DATA])
        self.migrate(XDG_DATA_HOME=str(data))
        self.assertFalse(data.exists() and self.files(data))

    def test_the_entry_goes_from_every_directory_ncurses_searches(self):
        # `poopterm --print-terminfo | sudo tic -x -` chose one of these.
        first, second = self.root / 'usr/share/terminfo', self.root / 'etc/terminfo'
        self.tool('infocmp', f'[ "$1" = -D ] && printf "%s\\n" "{first}" "{second}"')
        self.write(first / 'x/xterm-poopterm', first / 'x/xterm', second / 'p/poopterm')
        self.migrate()
        self.assertEqual(self.files(self.root / 'usr') + self.files(self.root / 'etc'), ['share/terminfo/x/xterm'])

    def test_a_second_run_finds_nothing_and_asks_for_no_root(self):
        self.write(self.prefix / 'bin/poopterm')
        self.tool('sudo', 'echo asked >&2; exit 1')
        self.assertNotIn('Nothing', self.migrate())
        self.prefix.chmod(0o555)
        self.addCleanup(self.prefix.chmod, 0o755)
        output = self.migrate()
        self.assertIn('Nothing', output)
        self.assertNotIn('asked', output)

    def test_the_link_the_readme_suggested_goes_but_not_an_app(self):
        link = self.home / 'Applications/Poopterm.app'
        link.parent.mkdir()
        link.symlink_to(self.root / 'gone/Poopterm.app')
        self.migrate()
        self.assertFalse(link.is_symlink())
        self.write(link / 'Contents/Info.plist')
        self.migrate()
        self.assertTrue((link / 'Contents/Info.plist').exists())

    def test_root_is_asked_once_and_only_for_what_we_cannot_write(self):
        if os.geteuid() == 0:
            self.skipTest('root writes everywhere')
        log = self.root / 'asked'
        self.tool('sudo', f'echo "$*" >> "{log}"')
        self.write(self.home / '.local/bin/poopterm', self.prefix / 'bin/poopterm',
                   self.prefix / 'share/applications/poopterm.desktop')
        for name in ['bin', 'share/applications']:
            (self.prefix / name).chmod(0o555)
            self.addCleanup((self.prefix / name).chmod, 0o755)
        self.migrate()
        removals = [line for line in log.read_text().splitlines() if line.startswith('rm ')]
        self.assertEqual(removals, [f'rm -f {self.prefix}/bin/poopterm {self.prefix}/share/applications/poopterm.desktop'])
        self.assertFalse((self.home / '.local/bin/poopterm').exists())

    def test_nothing_goes_while_the_old_one_runs(self):
        self.write(self.prefix / 'bin/poopterm')
        self.tool('pgrep', '[ "$*" = "-x poopterm" ] && echo 42')
        self.assertIn('still running', self.migrate(status=1))
        self.assertTrue((self.prefix / 'bin/poopterm').exists())

    def test_nothing_goes_while_this_terminal_has_the_old_name(self):
        self.write(self.prefix / 'share/terminfo/x/xterm-poopterm')
        for term in ['xterm-poopterm', 'poopterm']:
            self.assertIn(term, self.migrate(TERM=term, status=1))
        self.assertTrue((self.prefix / 'share/terminfo/x/xterm-poopterm').exists())

    def test_the_old_one_stays_until_the_new_one_is_installed(self):
        (self.prefix / 'bin/ara').unlink()
        self.write(self.prefix / 'bin/poopterm')
        self.assertIn('make install', self.migrate(status=1))
        # Nor is a file by that name enough, if it does not run.
        self.write(self.prefix / 'bin/ara')
        self.assertIn('make install', self.migrate(status=1))
        self.assertTrue((self.prefix / 'bin/poopterm').exists())
        # A package's, in /usr/bin, is as good; so is one not on the path.
        self.tool('ara', 'exit 1')
        self.migrate()
        self.assertFalse((self.prefix / 'bin/poopterm').exists())
        (self.tools / 'ara').unlink()
        (self.prefix / 'bin/ara').chmod(0o755)
        self.migrate()

    def test_a_desktop_that_cannot_be_told_stops_nothing(self):
        for name in ['update-desktop-database', 'gtk-update-icon-cache']:
            self.tool(name, 'exit 1')
        self.write(self.prefix / 'bin/poopterm', self.home / '.cache/poopterm/db', self.home / '.cache/arara/db')
        self.migrate()
        self.assertEqual(self.files(self.home), ['.cache/arara/db'])

    def test_files_of_a_package_are_left_to_its_package_manager(self):
        owned = self.prefix / 'share/terminfo/x/xterm-poopterm'
        for tool, query in [('pacman', '-Qqo'), ('dpkg', '-S'), ('rpm', '-qf')]:
            self.write(owned, self.prefix / 'bin/poopterm')
            self.tool(tool, f'[ "$1" = {query} ] && [ "$2" = "{owned}" ]')
            self.assertIn(f'Kept {owned}', self.migrate(), tool)
            self.assertEqual(self.files(self.prefix), ['bin/ara', 'share/terminfo/x/xterm-poopterm'], tool)
            self.tool(tool, 'exit 1')

    def test_a_configuration_that_asks_for_the_old_term_keeps_its_entry(self):
        # docs/configuration.md suggests it for hosts that know no other.
        entry = self.prefix / 'share/terminfo/x/xterm-poopterm'
        config = self.home / '.config/arara/config.toml'
        self.write(entry, self.prefix / 'bin/poopterm')
        self.write(config, text='theme = "steel"\n  term = "xterm-poopterm" # work\n')
        self.assertIn('config.toml', self.migrate())
        self.assertEqual(self.files(self.prefix), ['bin/ara', 'share/terminfo/x/xterm-poopterm'])
        # Only that setting counts, and only while it is one.
        self.write(config, text='# term = "xterm-poopterm"\nwallpaper = "poopterm.png"\n')
        self.migrate()
        self.assertFalse(entry.exists())

    def test_a_directory_with_something_in_it_is_named_and_kept(self):
        old, new = self.home / '.config/poopterm', self.home / '.config/arara'
        self.write(old / 'config.toml', new / 'config.toml')
        output = self.migrate()
        self.assertIn(f'Kept {old}', output)
        self.assertEqual(self.files(self.home), ['.config/arara/config.toml', '.config/poopterm/config.toml'])

    def test_a_directory_of_empty_files_goes(self):
        # An old one closed after the rename leaves a list of no tabs.
        old = self.home / '.local/state/poopterm'
        self.write(old / 'sessions.txt', text='')
        (old / 'inner').mkdir()
        self.write(self.home / '.local/state/arara/sessions.txt')
        self.migrate()
        self.assertFalse(old.exists())
        self.assertEqual(self.files(self.home), ['.local/state/arara/sessions.txt'])

    def test_a_link_in_an_old_directory_is_something(self):
        old = self.home / '.config/poopterm'
        self.write(self.home / 'dotfiles/config.toml', self.home / '.config/arara/config.toml')
        old.mkdir()
        (old / 'config.toml').symlink_to(self.home / 'dotfiles/config.toml')
        self.migrate()
        self.assertTrue((old / 'config.toml').is_symlink())

    def test_a_linked_directory_is_not_followed(self):
        target = self.home / 'dotfiles'
        target.mkdir()
        for kind in ['.config', '.cache']:
            (self.home / kind / 'arara').mkdir(parents=True)
            (self.home / kind / 'poopterm').symlink_to(target)
        self.assertIn('a link of yours', self.migrate())
        for kind in ['.config', '.cache']:
            self.assertTrue((self.home / kind / 'poopterm').is_symlink(), kind)

    def test_the_old_cache_goes_whatever_is_in_it(self):
        self.write(self.home / '.cache/poopterm/fonts/db', self.home / '.cache/arara/fonts/db')
        output = self.migrate()
        self.assertEqual(self.files(self.home), ['.cache/arara/fonts/db'])
        self.assertEqual(output, f"Removed {self.home / '.cache/poopterm'}, which Arara does not use.\n")

    def test_a_directory_with_no_new_one_is_left_for_arara_to_rename(self):
        # It also changes the paths in config.toml, which nothing here does.
        self.write(self.home / '.config/poopterm/config.toml', self.home / '.cache/poopterm/db')
        self.assertIn('Start Arara', self.migrate())
        self.assertEqual(self.files(self.home), ['.cache/poopterm/db', '.config/poopterm/config.toml'])

    def test_the_directories_follow_the_environment(self):
        env = {}
        for name in ['CONFIG', 'DATA', 'STATE', 'CACHE']:
            base = self.root / name.lower()
            (base / 'arara').mkdir(parents=True)
            self.write(base / 'poopterm/file', text='' if name != 'CACHE' else 'x')
            env[f'XDG_{name}_HOME'] = str(base)
        self.migrate(**env)
        for base in env.values():
            self.assertFalse((Path(base) / 'poopterm').exists(), base)
        # Like Arara, no attention to one that is not absolute.
        self.write(self.home / '.cache/arara/db', self.home / '.cache/poopterm/db')
        self.migrate(XDG_CACHE_HOME='cache')
        self.assertFalse((self.home / '.cache/poopterm').exists())

    def test_on_a_mac_the_one_directory_is_never_taken_for_a_cache(self):
        self.tool('uname', 'echo Darwin')
        support = self.home / 'Library/Application Support'
        self.write(support / 'poopterm/config.toml', support / 'arara/config.toml')
        output = self.migrate()
        self.assertEqual(self.files(support), ['arara/config.toml', 'poopterm/config.toml'])
        self.assertEqual(output.count('Kept'), 1, output)

    def test_a_cache_that_is_also_the_data_is_kept(self):
        base = self.root / 'both'
        self.write(base / 'poopterm/history', base / 'arara/history')
        output = self.migrate(XDG_DATA_HOME=str(base), XDG_CACHE_HOME=str(base))
        self.assertTrue((base / 'poopterm/history').exists())
        self.assertEqual(output.count(f'Kept {base}'), 1, output)

    def test_a_staged_migration_leaves_the_home_directory_alone(self):
        stage = self.root / 'stage'
        # The entry is where ncurses looks now, or where it was put at first.
        self.tool('infocmp', '[ "$1" = -D ] && echo /usr/share/terminfo')
        self.write(stage / 'usr/share/terminfo/p/poopterm', stage / 'usr/local/share/terminfo/p/poopterm',
                   stage / 'usr/local/bin/ara', stage / 'usr/local/bin/poopterm', self.home / '.local/bin/poopterm',
                   self.home / '.cache/poopterm/db', self.home / '.cache/arara/db')
        (stage / 'usr/local/bin/ara').chmod(0o755)
        self.migrate(DESTDIR=str(stage), PREFIX='/usr/local')
        self.assertEqual(self.files(stage), ['usr/local/bin/ara'])
        self.assertEqual(len(self.files(self.home)), 3)

    def test_make_runs_it(self):
        self.write(self.prefix / 'bin/poopterm')
        environment = {'PATH': str(self.tools), 'HOME': str(self.home), 'TERM': 'xterm-arara'}
        subprocess.run(['make', '-C', str(ROOT), 'migrate', f'PREFIX={self.prefix}'], env=environment,
                       capture_output=True, check=True)
        self.assertEqual(self.files(self.prefix), ['bin/ara'])


class Install(Host):
    """What `make install` does about the old name."""

    def setUp(self):
        super().setUp()
        self.binary = self.root / 'built'
        self.write(self.binary)
        # Compiles nothing: notes the names it was given, as links would be.
        self.tool('tic', 'for file; do :; done\n'
                         'grep "^xterm-arara|" "$file" | tr "|" "\\n" | while read -r name; do\n'
                         '\tcase $name in *" "*) continue ;; esac\n'
                         '\tmkdir -p "$3/${name%"${name#?}"}" && : > "$3/${name%"${name#?}"}/$name"\ndone')

    def install(self, **env):
        return self.script('--no-build', **{'ARARA_BIN': str(self.binary), **env})

    def names(self, prefix=None):
        return sorted(path.name for path in ((prefix or self.prefix) / 'share/terminfo').rglob('*') if path.is_file())

    def test_a_system_that_never_had_the_old_name_does_not_get_it(self):
        output = self.install()
        self.assertEqual(self.names(), ['arara', 'xterm-arara'])
        self.assertNotIn('migrate', output)

    def test_shells_from_before_the_rename_keep_their_entry(self):
        self.write(self.prefix / 'share/terminfo/x/xterm-poopterm')
        output = self.install()
        self.assertEqual(self.names(), ['arara', 'poopterm', 'xterm-arara', 'xterm-poopterm'])
        self.assertIn('make migrate', output)

    def test_a_migration_lasts_through_the_next_install(self):
        self.write(self.prefix / 'share/terminfo/p/poopterm', self.prefix / 'bin/poopterm')
        self.install()
        self.migrate()
        self.assertNotIn('migrate', self.install())
        self.assertEqual(self.names(), ['arara', 'xterm-arara'])
        self.assertFalse((self.prefix / 'bin/poopterm').exists())

    def test_a_configuration_that_asks_for_the_old_term_gets_its_entry(self):
        self.write(self.home / '.config/arara/config.toml', text='term = "xterm-poopterm"\n')
        output = self.install()
        self.assertIn('xterm-poopterm', self.names())
        # Nothing to take away, so nothing to suggest.
        self.assertNotIn('migrate', output)
        # The configuration may be somewhere else.
        self.write(self.root / 'other.toml', text='term = "poopterm"\n')
        prefix = self.root / 'second'
        self.install(PREFIX=str(prefix), HOME=str(self.root), ARARA_CONFIG=str(self.root / 'other.toml'))
        self.assertIn('poopterm', self.names(prefix))

    def test_a_package_has_both_names(self):
        # It is for any system, some of which have shells from before.
        stage = self.root / 'stage'
        self.write(self.prefix / 'bin/poopterm')
        output = self.install(DESTDIR=str(stage), PREFIX='/usr')
        self.assertEqual(self.names(stage / 'usr'), ['arara', 'poopterm', 'xterm-arara', 'xterm-poopterm'])
        self.assertNotIn('migrate', output)

    def test_the_small_entry_follows_the_same_rule(self):
        # macOS's tic refuses the full one.
        fake = (self.tools / 'tic').read_text().split('\n', 1)[1]
        self.tool('tic', 'for file; do :; done; grep -q "smglr=" "$file" && exit 1\n' + fake)
        self.assertIn('small terminfo entry', self.install())
        self.assertEqual(self.names(), ['arara', 'xterm-arara'])

    @unittest.skipUnless(shutil.which('tic') and shutil.which('infocmp'), 'needs ncurses')
    def test_the_real_tic_takes_the_entry_without_the_old_names(self):
        (self.tools / 'tic').unlink()
        (self.tools / 'tic').symlink_to(shutil.which('tic'))
        output = self.install()
        self.assertEqual(self.names(), ['arara', 'xterm-arara'])
        real = shutil.which('infocmp')
        entry = subprocess.run([real, '-x', '-1', '-A', str(self.prefix / 'share/terminfo'), 'xterm-arara'],
                               capture_output=True, text=True, check=True).stdout
        self.assertIn('xterm-arara|arara|Arara terminal emulator,', entry)
        # macOS's refuses the full entry.
        self.assertEqual('smglr=' in entry, 'small terminfo entry' not in output)


if __name__ == '__main__':
    unittest.main()
