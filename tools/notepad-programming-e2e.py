"""Real-window Markdown source/split/preview and editing check under Xvfb."""
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from e2e_common import Harness, changed_fraction, resolve_binary, sandbox_env, stable_capture  # noqa: E402

binary = resolve_binary(sys.argv[1])
output = Path(sys.argv[2] if len(sys.argv) > 2 else '/tmp/notepad-programming-e2e')

with tempfile.TemporaryDirectory(prefix='fellowship-notepad-markdown-') as temp:
    root = Path(temp)
    sample = root / 'native.md'
    sample.write_text('# Native Markdown\n\n**Rendered without a browser.**\n\n```rust\nfn main() {}\n```\n')
    env = sandbox_env(root)
    with Harness(binary, output, root, env) as h:
        app, db = h.app, h.database
        h.step('Markdown Source, Split and Preview')
        app.launch(sample)
        app.wait_for(lambda: db.active_file() == str(sample), 'Markdown file did not open')
        source = stable_capture(app, 'source')
        app.key('ctrl+shift+m')
        split = output / 'split.png'
        app.wait_for(lambda: changed_fraction(source, app.capture(split)) > 0.02, 'Split mode did not render')
        app.key('ctrl+shift+m')
        preview = output / 'preview.png'
        app.wait_for(lambda: changed_fraction(split, app.capture(preview)) > 0.02, 'Preview mode did not render')

        h.step('Return to Source and edit the original document')
        app.key('ctrl+shift+m')
        app.key('ctrl+End')
        app.type_text('\nRecovered from Source mode.')
        app.wait_for(
            lambda: (db.document(sample) or ('',))[0].endswith('Recovered from Source mode.'),
            'Markdown source edit was not snapshotted',
        )
        assert sample.read_text().endswith('```\n'), 'Session persistence unexpectedly saved over the Markdown file'
        app.key('ctrl+shift+w')
        assert app.wait_exit() == 0
        print('PASS: native Markdown source/split/preview, source editing, no implicit document overwrite')
