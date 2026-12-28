"""The Homebrew formula: the command it installs, and the way there from `poopterm`."""
import json
import re
import shutil
import subprocess
import unittest
from pathlib import Path

ROOT = Path(__file__).parents[1]
FORMULA = (ROOT / 'Formula/arara.rb').read_text()


class Formula(unittest.TestCase):
    def test_brew_upgrade_follows_the_rename(self):
        # Homebrew reads this file at the tap's root and moves installations.
        renames = json.loads((ROOT / 'formula_renames.json').read_text())
        self.assertEqual(renames, {'poopterm': 'arara'})
        for old, new in renames.items():
            self.assertFalse((ROOT / f'Formula/{old}.rb').exists())
            self.assertTrue((ROOT / f'Formula/{new}.rb').exists())

    def test_it_installs_and_tests_the_command_ara(self):
        self.assertTrue(FORMULA.startswith('class Arara < Formula\n'))
        # `arara` is TeX Live's, which Homebrew links into the same bin.
        self.assertEqual(set(re.findall(r'bin\.install "([^"]+)"', FORMULA)), {'target/release/ara'})
        self.assertIn('shell_output("#{bin}/ara --version")', FORMULA)
        self.assertIn('assert_equal "arara #{version}"', FORMULA)

    def test_the_app_keeps_its_bundle_id(self):
        # macOS keeps permissions and window state by it.
        self.assertIn('<key>CFBundleIdentifier</key><string>labs.poopterm.app</string>', FORMULA)

    def test_mac_users_are_told_how_to_get_an_app_that_stays_in_the_dock(self):
        caveats = FORMULA.partition('def caveats')[2]
        self.assertIn('ara --install-app', caveats)
        # The versioned app must not be what people open and pin.
        self.assertNotIn('Arara.app. Open', caveats)

    @unittest.skipUnless(shutil.which('ruby'), 'needs ruby')
    def test_it_is_valid_ruby(self):
        subprocess.run(['ruby', '-c', str(ROOT / 'Formula/arara.rb')], check=True, capture_output=True)


if __name__ == '__main__':
    unittest.main()
