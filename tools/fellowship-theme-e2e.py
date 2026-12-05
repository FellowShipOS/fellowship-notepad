"""Verify a running Fellowship-feature window follows an applied mode change."""
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e2e_common import Harness, changed_fraction, resolve_binary, sandbox_env, stable_capture  # noqa: E402

binary = resolve_binary(sys.argv[1])
output = Path(sys.argv[2] if len(sys.argv) > 2 else '/tmp/notepad-theme-e2e')
THEME = '''format_version = 1
id = "notepad-test"
name = "Notepad Test"
author = "FellowshipOS tests"
order = 1
[dark]
window = "#17231f"
panel = "#21352e"
text = "#edf4ef"
accent = "#d4a94f"
[light]
window = "#f5f3ed"
panel = "#e6e9e2"
text = "#24332d"
accent = "#315f55"
'''

with tempfile.TemporaryDirectory(prefix='fellowship-notepad-theme-') as temp:
    root = Path(temp)
    themes = root / 'themes'
    themes.mkdir()
    (themes / 'notepad-test.toml').write_text(THEME)
    env = sandbox_env(root)
    env['FELLOWSHIP_THEMES_DIR'] = str(themes)
    env['FELLOWSHIP_THEME'] = 'notepad-test'
    mode = root / 'config/fellowship/mode'
    mode.parent.mkdir(parents=True)
    mode.write_text('mode = dark\n')
    with Harness(binary, output, root, env) as h:
        app = h.app
        h.step('Fellowship shared theme starts in dark mode')
        app.launch()
        config = root / 'config/fellowship-notepad/config.toml'
        app.wait_for(lambda: config.exists() and 'theme = "fellowship"' in config.read_text(), 'Fellowship theme was not selected')
        dark = stable_capture(app, 'dark')

        h.step('Mode changes without a restart')
        mode.write_text('mode = light\n')
        light = output / 'light.png'
        app.wait_for(lambda: changed_fraction(dark, app.capture(light)) > 0.5, 'Running window did not adopt light mode')
        assert app.alive and app.window, 'Theme change replaced or crashed the application window'
        app.key('ctrl+shift+w')
        assert app.wait_exit() == 0
        print('PASS: shared Fellowship theme and runtime dark-to-light change without restart')
