"""Tests for reader-facing changelog entries."""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import changelog  # noqa: E402

FIX_BODY = '''Fixes the dot repeat.

## Changelog

- Fixed `.` repeating the `o` that opens a block after its properties

## Test plan

- ran it
'''

RELEASE = '''# Changelog

## [Unreleased]

## [0.0.147](https://github.com/codekiln/logseq-gardener/compare/v0.0.146...v0.0.147) - 2026-12-20

### Added

- *(nvim)* add a page picker (#1300)

### Fixed

- *(parity)* measure plugins by the median (#1259)
- *(nvim)* make . repeat the o that opens a block after its properties (#1262)
- *(nvim)* start a block's first child from o and Enter (#1226)

## [0.0.146](https://github.com/codekiln/logseq-gardener/compare/v0.0.145...v0.0.146) - 2026-12-19

### Fixed

- *(nvim)* untouched older entry (#1200)
'''


class CheckTest(unittest.TestCase):
    def test_releasing_without_section_fails_with_example(self):
        problems = changelog.check('🩹 fix(nvim): repeat o', 'No section here.')
        self.assertEqual(len(problems), 1)
        self.assertIn('## Changelog', problems[0])

    def test_releasing_with_empty_section_fails(self):
        body = '## Changelog\n\n<!-- write bullets -->\n\n## Test plan\n'
        self.assertEqual(len(changelog.check('✨ feat: add x', body)), 1)

    def test_valid_section_passes(self):
        self.assertEqual(changelog.check('🩹 fix(nvim): repeat o', FIX_BODY), [])

    def test_none_passes(self):
        self.assertEqual(changelog.check('🩹 fix(parity): median', '## Changelog\n\nNone\n'), [])
        self.assertEqual(changelog.check('🩹 fix(parity): median', '## Changelog\n\nNone.\n'), [])

    def test_attribution_line_is_not_part_of_the_last_section(self):
        attribution = '\U0001f916 Generated with [Claude Code](https://claude.com/claude-code)'
        self.assertEqual(changelog.check('\U0001fa79 fix(nvim): repeat o', '## Changelog\n\nNone\n\n' + attribution + '\n'), [])
        body = '## Changelog\n\n- Fixed `.` repeating the `o`\n\n' + attribution + '\n'
        self.assertEqual(changelog.changelog_section(body), ['Fixed `.` repeating the `o`'])

    def test_non_releasing_without_section_passes(self):
        self.assertEqual(changelog.check('📝 docs: update install', ''), [])

    def test_breaking_needs_section(self):
        self.assertEqual(len(changelog.check('♻️ refactor!: rename keys', '')), 1)

    def test_bad_bullets_are_named(self):
        body = '## Changelog\n\n- *(nvim)* make . repeat\n- 🩹 fix it\n- make it better\n- Added `:Lsg page`\n'
        problems = changelog.check('📝 docs: x', body)
        self.assertEqual(len(problems), 3)
        self.assertIn('scope', problems[0])
        self.assertIn('Added', problems[2])

    def test_wrapped_bullet_joins_lines(self):
        body = '## Changelog\n\n- Added a key\n  that does a thing\n'
        self.assertEqual(changelog.changelog_section(body), ['Added a key that does a thing'])


class RewriteTest(unittest.TestCase):
    def rewrite(self, bodies):
        return changelog.rewrite_section(RELEASE, bodies.get)

    def test_spec_scenarios(self):
        out = self.rewrite({
            1262: FIX_BODY,
            1259: '## Changelog\n\nNone\n',
            1300: '## Changelog\n\n- Added `<leader>sp` to pick a page\n- Improved page names in the picker\n',
        })
        newest = out.split('## [0.0.147]')[1].split('## [0.0.146]')[0]
        self.assertEqual(
            newest.splitlines()[2:7],
            [
                '- Added `<leader>sp` to pick a page (#1300)',
                '- Improved page names in the picker (#1300)',
                "- Start a block's first child from o and Enter (#1226)",
                '- Fixed `.` repeating the `o` that opens a block after its properties (#1262)',
                '',
            ],
        )
        self.assertNotIn('###', newest)
        self.assertNotIn('median', newest)
        self.assertIn('- *(nvim)* untouched older entry (#1200)', out)

    def test_title_fallback_keeps_release_order(self):
        out = self.rewrite({})
        newest = out.split('## [0.0.147]')[1].split('## [0.0.146]')[0]
        bullets = [line for line in newest.splitlines() if line.startswith('- ')]
        self.assertEqual(bullets[0], '- Add a page picker (#1300)')
        self.assertEqual(bullets[-1], "- Start a block's first child from o and Enter (#1226)")

    def test_all_none_writes_placeholder(self):
        text = '# Changelog\n\n## [Unreleased]\n\n## [0.0.2](x) - 2026-12-20\n\n### Fixed\n\n- a (#1)\n'
        out = changelog.rewrite_section(text, {1: '## Changelog\n\nNone'}.get)
        self.assertTrue(out.endswith(changelog.EMPTY_RELEASE + '\n'))

    def test_rewrite_is_stable(self):
        bodies = {1262: FIX_BODY, 1300: '## Changelog\n\n- Added a\n- Added b\n'}
        once = self.rewrite(bodies)
        self.assertEqual(changelog.rewrite_section(once, bodies.get), once)

    def test_breaking_marker_is_kept(self):
        text = '## [0.1.0](x) - 2026-12-20\n\n### Changed\n\n- [**breaking**] *(cli)* rename (#5)\n'
        out = changelog.rewrite_section(text, {5: '## Changelog\n\n- Renamed `lsg x` to `lsg y`'}.get)
        self.assertIn('- [**breaking**] Renamed `lsg x` to `lsg y` (#5)', out)



NOTES_CHANGELOG = '''# Changelog

## [Unreleased]

## [0.0.204](https://github.com/codekiln/logseq-gardener/compare/v0.0.203...v0.0.204) - 2026-12-29

- Added `\\ja` to read recent journals one after another (#1654)
- Fixed a release sometimes coming out without its `dist-manifest.json` (#1661)

## [0.0.203](https://github.com/codekiln/logseq-gardener/compare/v0.0.202...v0.0.203) - 2026-12-29

- Added a code lens (#1649)
'''


class ReleaseNotesTest(unittest.TestCase):
    def test_notes_that_leave_out_a_bullet_report_it(self):
        notes = '## Release Notes\n\n- Fixed a release sometimes coming out without its `dist-manifest.json` (#1661)\n'
        self.assertEqual(changelog.missing_notes(NOTES_CHANGELOG, '0.0.204', notes),
                         ['- Added `\\ja` to read recent journals one after another (#1654)'])

    def test_notes_with_every_bullet_pass(self):
        notes = '## Release Notes\n\n- Added a code lens (#1649)\n\n## Download logseq-gardener 0.0.203\n'
        self.assertEqual(changelog.missing_notes(NOTES_CHANGELOG, '0.0.203', notes), [])

    def test_a_version_with_no_section_has_no_bullets(self):
        self.assertEqual(changelog.version_bullets(NOTES_CHANGELOG, '0.0.20'), [])

    def test_released_versions_skip_unreleased(self):
        self.assertEqual(changelog.released_versions(NOTES_CHANGELOG), ['0.0.204', '0.0.203'])


if __name__ == '__main__':
    unittest.main()
