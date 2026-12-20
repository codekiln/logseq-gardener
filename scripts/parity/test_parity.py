"""Unit tests for the parity harness; they need no garden, network or browser."""
import contextlib
import gzip
import io
import json
import os
import shutil
import struct
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import budgets  # noqa: E402
import build  # noqa: E402
import build_bench  # noqa: E402
import common  # noqa: E402
import compare  # noqa: E402
import logseq_db  # noqa: E402
import metrics  # noqa: E402
import perf  # noqa: E402
import publish_bench  # noqa: E402
import sample_garden  # noqa: E402
import serve  # noqa: E402

TESTDATA = HERE / 'testdata'


class LogseqDbTest(unittest.TestCase):
    def setUp(self):
        self.pages = {p.name: p for p in logseq_db.read_pages(TESTDATA / 'db.gz')}

    def test_page_records(self):
        self.assertEqual(set(self.pages), {'tmux & co', '2026-10-23 fri', 'reference only'})
        self.assertTrue(self.pages['2026-10-23 fri'].journal)
        self.assertFalse(self.pages['tmux & co'].journal)

    def test_content_flag(self):
        self.assertTrue(self.pages['tmux & co'].has_content)
        self.assertTrue(self.pages['2026-10-23 fri'].has_content)
        self.assertFalse(self.pages['reference only'].has_content)

    def test_escaped_characters_and_cached_keys(self):
        self.assertEqual(self.pages['tmux & co'].title, 'Tmux & Co <"quoted"> it\'s')
        self.assertEqual(self.pages['2026-10-23 fri'].title, '2026-10-23 Fri')

    def test_missing_prefix(self):
        with self.assertRaisesRegex(logseq_db.FormatError, 'window.logseq_db='):
            logseq_db.decode_assignment('logseq_db="[]"')

    def test_missing_tag(self):
        with self.assertRaisesRegex(logseq_db.FormatError, 'datascript/DB'):
            logseq_db.decode_assignment('window.logseq_db="[1]"')


class TitleMappingTest(unittest.TestCase):
    def test_normalize(self):
        self.assertEqual(common.normalize('Café Notes'), 'café notes')

    def test_logseq_route(self):
        self.assertEqual(common.logseq_route('tmux'), '#/page/tmux')
        self.assertEqual(common.logseq_route('My Notes/Q & A'), '#/page/my%20notes%2Fq%20%26%20a')

    def test_lsg_index(self):
        links = common.lsg_pages((TESTDATA / 'index.html').read_text(encoding='utf-8'))
        self.assertEqual(links, {
            'tmux': 'p-07f89207b4ba08a4.html',
            'My Notes': 'p-0d63d4f0f8744f66.html',
            'My Notes/Q & A': 'p-22ec7f0ad9df5075.html',
        })

    def test_lsg_index_reads_the_all_pages_data_file(self):
        with tempfile.TemporaryDirectory() as site:
            (Path(site) / '_pages').mkdir()
            (Path(site) / 'pages.html').write_text(
                '<div class="all-pages" data-list-src="_pages/list.json"><table><tbody>'
                '<tr><td><a href="p-07f89207b4ba08a4.html">tmux</a></td></tr></tbody></table></div>',
                encoding='utf-8')
            (Path(site) / '_pages' / 'list.json').write_text(
                '[["tmux",null,"p",3,null,null],["My Notes",null,"n",0,null,null],'
                '["Renamed","p-0000000000000001.html","p",0,null,null]]', encoding='utf-8')
            self.assertEqual(common.lsg_index(site), {
                'tmux': ('tmux', common.lsg_route('tmux')),
                'my notes': ('My Notes', common.lsg_route('My Notes')),
                'renamed': ('Renamed', 'p-0000000000000001.html'),
            })

    def test_targets(self):
        index = {'tmux': ('tmux', 'p-1.html')}
        self.assertEqual(serve.targets('Tmux', {'tmux'}, index), {'logseq': '#/page/tmux', 'lsg': 'p-1.html'})
        self.assertEqual(serve.targets('2026-10-23 Fri', {'2026-10-23 fri'}, index),
                         {'logseq': '#/page/2026-10-23%20fri', 'lsg': None})
        self.assertEqual(serve.targets('All pages', set(), index), {'logseq': '#/all-pages', 'lsg': 'pages.html'})
        with tempfile.TemporaryDirectory() as site:
            self.assertEqual(serve.targets('All pages', set(), index, site)['lsg'], 'index.html')
            (Path(site) / 'pages.html').write_text('', encoding='utf-8')
            self.assertEqual(serve.targets('All pages', set(), index, site)['lsg'], 'pages.html')


class BuildTest(unittest.TestCase):
    def test_page_title(self):
        self.assertEqual(build.page_title('My___Notes%3A Q.md'), 'My/Notes: Q')

    def test_valid_root(self):
        self.assertTrue(build.valid_root('tmux'))
        self.assertFalse(build.valid_root(' tmux'))
        self.assertFalse(build.valid_root('a/ b'))
        self.assertFalse(build.valid_root('a\tb'))

    def test_roots(self):
        with tempfile.TemporaryDirectory() as temp:
            for name in ('Tools___tmux.md', 'Tools.md', 'Notes.org', '%20Space.md', 'image.png', 'contents.md'):
                (Path(temp) / name).write_text('- x\n', encoding='utf-8')
            selected, skipped = build.roots(temp)
        self.assertEqual(selected, ['Contents', 'Notes', 'Tools'])
        self.assertEqual(skipped, ['%20Space.md'])

    def test_options_select_every_page_and_journal(self):
        self.assertIn('--include-all', build.OPTIONS)
        self.assertIn('--journals', build.OPTIONS)
        self.assertNotIn('--include', build.OPTIONS)


class CompareTest(unittest.TestCase):
    def test_hidden_patterns(self):
        config = ';; :hidden ["/x"]\n :hidden [\n "README.md",\n "pages/secret.md"]\n'
        self.assertEqual(compare.hidden_patterns(config), ['README.md', 'pages/secret.md'])

    def test_is_hidden(self):
        self.assertTrue(compare.is_hidden('pages/secret.md', ['pages/secret']))
        self.assertTrue(compare.is_hidden('pages/secret.md', ['/pages']))
        self.assertFalse(compare.is_hidden('pages/README.md', ['README.md']))

    def test_groups(self):
        page = logseq_db.Page
        logseq_pages = [
            page('both', 'Both', False, True),
            page('2026-10-23 fri', '2026-10-23 Fri', True, True),
            page('ref', 'Ref', False, False),
            page('secret', 'Secret', False, True),
            page('a/ /b', 'A/ /B', False, True),
            page('a/ b', 'A/ B', False, True),
            page('other', 'Other', False, True),
        ]
        groups = compare.group_pages(logseq_pages, {'both': 'Both', 'lsg only': 'LSG Only'}, {'secret'})
        self.assertEqual(groups['journals'], ['2026-10-23 Fri'])
        self.assertEqual(groups['reference_only'], ['Ref'])
        self.assertEqual(groups['hidden'], ['Secret'])
        self.assertEqual(groups['unselectable'], ['A/ /B'])
        self.assertEqual(groups['other'], ['A/ B', 'Other'])
        self.assertEqual(groups['lsg_only'], [{'title': 'LSG Only', 'hidden_in_logseq': False}])

    def test_the_run_records_the_logseq_build_it_extracted(self):
        with tempfile.TemporaryDirectory() as temp:
            run = Path(temp)
            (run / common.LOGSEQ_BUILD_FILE).write_text(json.dumps({'ref': 'abc', 'commit': 'abc123'}))
            self.assertEqual(common.logseq_build_commit(run, run / 'no-garden'), 'abc123')

    def test_journal_wins_over_reference_only(self):
        groups = compare.group_pages([logseq_db.Page('2026-01-01 thu', '2026-01-01 Thu', True, False)], {}, set())
        self.assertEqual(groups['journals'], ['2026-01-01 Thu'])
        self.assertEqual(groups['reference_only'], [])


class BuildPluginBudgetTest(unittest.TestCase):
    def test_derived_rows_take_each_list_to_its_closing_tag(self):
        page = ('<ul class="outline"><li>a<ul><li>b</li></ul>'
                '<ul class="lsg-derived" data-lsg-plugin="p"><li>x<ul><li>y</li></ul></li></ul></li></ul>'
                '<ul class="outline lsg-derived" data-lsg-plugin="q"><li>z</li></ul><section></section>')
        self.assertEqual(budgets.derived_rows(page),
                         '<ul class="lsg-derived" data-lsg-plugin="p"><li>x<ul><li>y</li></ul></li></ul>'
                         '<ul class="outline lsg-derived" data-lsg-plugin="q"><li>z</li></ul>')
        self.assertEqual(budgets.derived_rows('<ul class="outline"><li>a</li></ul>'), '')


class FirstPartyBudgetTest(unittest.TestCase):
    def test_every_shipped_plugin_has_a_budget_table(self):
        loaded = metrics.load_budgets()
        shipped = budgets.shipped_first_party()
        self.assertIn('podcast-episode', shipped)
        for plugin in shipped:
            self.assertEqual(sorted(loaded['plugins'][plugin]), ['build_ms_per_page', 'page_growth_gzip_kb',
                                                               'phone_heap_growth_mb', 'script_styles_gzip_kb'])

    def test_first_party_perf_rows_and_failures(self):
        loaded = metrics.load_budgets()
        row = {'page': 'GitP/A', 'profile': 'phone', 'build': 'lsg', 'title_ms': 2000, 'data_before_title': 40_000,
               'script_before_title': 2_000, 'peak_heap': 3_000_000}
        report = {'measured': '2026-11-08', 'garden_commit': 'abcdef1', 'lsg': '1234567',
                  'plugins': ['ableton-set', 'podcast-episode', 'sequence-header'],
                  'loads': 3, 'pages': [row, {**row, 'build': 'logseq', 'title_ms': 9000}],
                  'heap': {'all_mb': 5.6, 'without_episode_mb': 5.1, 'host_mb': 5.0, 'set_mb': 5.3, 'without_set_mb': 5.1,
                           'growth_mb': {'ableton-set': 0.2, 'podcast-episode': 0.5, 'sequence-header': 0.1},
                           'playing': True, 'set_view': True},
                  'sizes': {'script_styles_gzip': {'ableton-set': 3100, 'podcast-episode': 2936, 'sequence-header': 1400},
                            'plugin_script_before_title': 0}}
        text = '\n'.join(perf.first_party_markdown(report, loaded))
        self.assertIn('## First-party plugins', text)
        self.assertIn('| GitP/A | phone | lsg | **2000** | 40.0 | 2.0 | 3.0 |', text)
        self.assertIn('| GitP/A | phone | logseq | 9000 |', text)
        self.assertIn('| `podcast-episode` | 0.50 | 1 | 2,936 | 8,000 |', text)
        self.assertIn('| `sequence-header` | 0.10 | 0.2 | 1,400 | 1,500 |', text)
        self.assertIn('| `ableton-set` | 0.20 | 0.5 | 3,100 | 4,000 |', text)
        self.assertIn('5.30 MB with every plugin on and 5.10 MB with `ableton-set` blocked', text)
        self.assertEqual(perf.first_party_failures(report, loaded), ['GitP/A (phone): title_ms 2,000.0 over 1500'])
        report['heap']['growth_mb'] = {'ableton-set': 0.6, 'podcast-episode': 1.5, 'sequence-header': 0.3}
        report['heap']['set_view'] = False
        failures = perf.first_party_failures(report, loaded)
        self.assertIn('ableton-set: phone heap grows 0.60 MB, over 0.5', failures)
        self.assertIn(f'ableton-set: no track view on {perf.FIRST_PARTY_SET} after the navigations', failures)
        self.assertIn('podcast-episode: phone heap grows 1.50 MB, over 1', failures)
        self.assertIn('sequence-header: phone heap grows 0.30 MB, over 0.2', failures)
        self.assertIn('| `sequence-header` | **0.30** |', '\n'.join(perf.first_party_markdown(report, loaded)))

    def test_plugins_key_is_added_to_the_top_level_map(self):
        with tempfile.TemporaryDirectory() as temp:
            garden = Path(temp)
            (garden / 'logseq').mkdir()
            (garden / 'logseq' / 'config.edn').write_text('{:a 1\n :b #{:c}}\n', encoding='utf-8')
            budgets.with_plugins_key(garden, ['podcast-episode', 'sequence-header'], ':x true')
            self.assertEqual((garden / 'logseq' / 'config.edn').read_text(encoding='utf-8'),
                             '{:a 1\n :b #{:c} :lsg/plugins [:podcast-episode :sequence-header] :x true}\n')

    def test_plugins_key_replaces_the_garden_own(self):
        with tempfile.TemporaryDirectory() as temp:
            garden = Path(temp)
            (garden / 'logseq').mkdir()
            (garden / 'logseq' / 'config.edn').write_text(
                '{:a 1\n ;; :lsg/plugins [:old]\n :lsg/plugins [:podcast-episode]\n :b 2}\n', encoding='utf-8')
            budgets.with_plugins_key(garden, ['ableton-set'])
            self.assertEqual((garden / 'logseq' / 'config.edn').read_text(encoding='utf-8'),
                             '{:a 1\n ;; :lsg/plugins [:old]\n \n :b 2 :lsg/plugins [:ableton-set] }\n')


class InstallBudgetTest(unittest.TestCase):
    LIMITS = {'install': {'page_growth_kb': 0.5, 'page_growth_gzip_kb': 0.3, 'script_kb': 1.5, 'script_gzip_kb': 1,
                          'manifest_kb': 1, 'icon_kb': 256, 'build_ms': 1000},
              'desktop': {'data_before_title_kb': 100, 'script_before_title_kb': 16},
              'phone': {'data_before_title_kb': 100, 'script_before_title_kb': 16}}

    def sites(self, temp, script=b'x' * 600, manifest=b'm' * 240, icon=b'i' * 2000, extra=b''):
        """A build without the key and one with it, each holding one page."""
        page = b'<!doctype html><html><head><title>A</title></head><body><main>text</main></body></html>'
        plain, site = Path(temp) / 'plain', Path(temp) / 'site'
        for root in (plain, site):
            root.mkdir()
            (root / 'a.html').write_bytes(page)
            (root / 'lsg-site.css').write_bytes(b'a{}')
        (site / 'a.html').write_bytes(page.replace(b'</head>', b'<link rel="manifest" href="lsg.webmanifest"></head>'))
        (site / 'lsg-install.js').write_bytes(script)
        (site / 'lsg.webmanifest').write_bytes(manifest)
        (site / 'lsg-icon.png').write_bytes(icon + extra)
        return plain, site

    def check(self, plain, site):
        with contextlib.redirect_stdout(io.StringIO()):
            return budgets.check_install(plain, site, plain, site, self.LIMITS)

    def test_a_site_inside_every_row_passes(self):
        with tempfile.TemporaryDirectory() as temp:
            self.assertEqual(self.check(*self.sites(temp)), [])

    def test_each_row_names_the_file_it_fails_on(self):
        for kwargs, row in (({'script': b'x' * 1600}, 'script_kb'), ({'manifest': b'm' * 1100}, 'manifest_kb'),
                            ({'icon': b'i' * 257_000}, 'icon_kb')):
            with tempfile.TemporaryDirectory() as temp:
                failures = self.check(*self.sites(temp, **kwargs))
                self.assertEqual([f for f in failures if row in f][:1], failures[:1], f'{row}: {failures}')
                self.assertTrue(failures and row in failures[0], f'{row}: {failures}')

    def test_page_growth_over_the_row_fails(self):
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            (site / 'a.html').write_bytes((site / 'a.html').read_bytes() + b'<!--' + b'z' * 600 + b'-->')
            failures = self.check(plain, site)
            self.assertTrue(any('page_growth_kb: a.html grows' in f for f in failures), failures)

    def test_a_missing_or_stray_file_and_a_service_worker_fail(self):
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            (site / 'lsg-install.js').unlink()
            self.assertEqual(self.check(plain, site), ['lsg-install.js: missing from the build with :lsg/install'])
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            (plain / 'lsg.webmanifest').write_bytes(b'{}')
            self.assertEqual(self.check(plain, site), ['lsg.webmanifest: written without :lsg/install'])
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            (site / 'sw.js').write_bytes(b'self.addEventListener("fetch", () => {})')
            self.assertIn('sw.js: a service worker file', self.check(plain, site))
            (site / 'sw.js').unlink()
            (site / 'lsg-shell.js').write_bytes(b'navigator.serviceWorker.register("x")')
            self.assertIn('lsg-shell.js: names serviceWorker', self.check(plain, site))

    def test_search_files_must_match_without_the_key(self):
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            (site / 'lsg-search-titles.json').write_bytes(b'[]')
            self.assertIn('search files differ from the build without :lsg/install', self.check(plain, site))

    def test_growth_must_not_change_with_the_garden(self):
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            other = Path(temp) / 'other'
            shutil.copytree(site, other)
            (other / 'a.html').write_bytes((other / 'a.html').read_bytes() + b'<!--y-->')
            with contextlib.redirect_stdout(io.StringIO()):
                failures = budgets.check_install(plain, site, plain, other, self.LIMITS)
            self.assertTrue(any('when the garden gains' in f for f in failures), failures)

    def test_the_fixture_icon_is_a_valid_square_png_and_the_key_lands_in_the_config(self):
        with tempfile.TemporaryDirectory() as temp:
            garden = Path(temp)
            (garden / 'logseq').mkdir()
            (garden / 'logseq' / 'config.edn').write_text('{:a 1}\n', encoding='utf-8')
            budgets.with_install_key(garden)
            icon = (garden / 'assets' / 'app-icon.png').read_bytes()
            self.assertEqual(icon[:8], b'\x89PNG\r\n\x1a\n')
            self.assertEqual(struct.unpack('>II', icon[16:24]), (512, 512))
            self.assertLess(len(icon), 256_000)
            self.assertEqual((garden / 'logseq' / 'config.edn').read_text(encoding='utf-8'),
                             '{:a 1 ' + budgets.INSTALL_KEY + '}\n')


class InstallBuildBenchTest(unittest.TestCase):
    def test_the_install_variant_copies_the_garden_adds_the_key_and_an_icon_and_leaves_the_original(self):
        with tempfile.TemporaryDirectory() as temp:
            garden = Path(temp) / 'garden'
            (garden / 'logseq').mkdir(parents=True)
            (garden / 'logseq' / 'config.edn').write_text('{:a 1}\n', encoding='utf-8')
            (garden / 'pages').mkdir()
            (garden / 'pages' / 'A.md').write_text('- a\n', encoding='utf-8')
            copy = build_bench.garden_with_install(garden, Path(temp) / 'copy')
            self.assertEqual((copy / 'logseq' / 'config.edn').read_text(encoding='utf-8'),
                             '{:a 1 ' + budgets.INSTALL_KEY + '}\n')
            self.assertTrue((copy / 'assets' / 'app-icon.png').is_file())
            self.assertTrue((copy / 'pages' / 'A.md').is_file())
            self.assertEqual((garden / 'logseq' / 'config.edn').read_text(encoding='utf-8'), '{:a 1}\n')
            self.assertFalse((garden / 'assets').exists())

    def test_build_ms_is_above_the_measured_noise_of_a_whole_build(self):
        # The same code measured -236 to +219 ms (median of 5 paired rounds) across CI runs
        # (issue #614); a budget under that spread fails a pull request at random.
        noise_ms = 236 + 219
        self.assertGreater(metrics.load_budgets()['install']['build_ms'], noise_ms)

    def test_the_key_may_add_at_most_build_ms_to_the_whole_build(self):
        def rounds(plain, keyed):
            return {'copy without key': {'seconds': plain}, 'install': {'seconds': keyed}}
        slow = rounds([20.0, 20.1, 19.9], [20.08, 20.18, 19.98])
        self.assertEqual(build_bench.install_failure(slow, 50),
                         'install: the key adds 80 ms to the build, over 50 (build_ms)')
        fine = rounds([20.0, 20.1, 19.9], [20.03, 20.13, 19.93])
        self.assertIsNone(build_bench.install_failure(fine, 50))
        faster = rounds([20.0, 20.1, 19.9], [19.9, 20.0, 19.8])
        self.assertIsNone(build_bench.install_failure(faster, 50))
        # A slow moment hits both builds of a round and cancels; one outlier round does not count.
        noisy = rounds([20.0, 22.0, 19.9, 20.0, 20.1], [20.01, 22.02, 19.91, 21.5, 20.11])
        self.assertIsNone(build_bench.install_failure(noisy, 50))
        self.assertAlmostEqual(noisy['install']['added_ms'], 10, places=3)


class NoOpBuildBenchTest(unittest.TestCase):
    def test_the_in_process_no_op_is_compared_by_the_median_of_paired_rounds(self):
        # Issue #1256: the runner slowed after the first plain build, so the fastest no-op build is
        # one second slower than the fastest plain build. Only the first round holds that second; the
        # other rounds differ by 10 ms or less, so the median of the rounds is 10 ms.
        results = {'SDK example without plugins': {'seconds': [20.0, 21.0, 21.0]},
                   'in-process no-op with blocks': {'seconds': [21.01, 21.01, 21.0]}}
        added = build_bench.added_ms(results, 'in-process no-op with blocks', 'SDK example without plugins')
        self.assertAlmostEqual(added, 10, places=3)
        self.assertAlmostEqual(results['in-process no-op with blocks']['added_ms'], 10, places=3)

    def test_a_no_op_that_slows_every_round_still_adds_its_time(self):
        results = {'lsg without plugins': {'seconds': [20.0, 22.0, 20.1]},
                   'process no-op with blocks': {'seconds': [21.0, 23.0, 21.1]}}
        self.assertAlmostEqual(build_bench.added_ms(results, 'process no-op with blocks', 'lsg without plugins'),
                               1000, places=3)


class OfflineBudgetTest(unittest.TestCase):
    LIMITS = {'offline': {'sw_kb': 5, 'sw_gzip_kb': 2, 'script_kb': 2, 'script_gzip_kb': 1, 'page_growth_kb': 0.6,
                          'page_growth_gzip_kb': 0.3, 'nav_overhead_ms': 50, 'memory_growth_mb': 2,
                          'cache_pages': 250, 'cache_mb': 32, 'build_ms': 1000},
              'desktop': {'data_before_title_kb': 100, 'script_before_title_kb': 16},
              'phone': {'data_before_title_kb': 100, 'script_before_title_kb': 16}}

    def sites(self, temp, worker=b'w' * 4000, script=b's' * 1500):
        """A build without the key and one with it, each holding one page."""
        page = b'<!doctype html><html><head><title>A</title></head><body><main>text</main></body></html>'
        plain, site = Path(temp) / 'plain', Path(temp) / 'site'
        for root in (plain, site):
            root.mkdir()
            (root / 'a.html').write_bytes(page)
        (site / 'a.html').write_bytes(page.replace(b'</head>', b'<script defer src="lsg-offline.js"></script></head>'))
        (site / 'lsg-sw.js').write_bytes(worker)
        (site / 'lsg-offline.js').write_bytes(script)
        return plain, site

    def check(self, plain, site, large=None):
        with contextlib.redirect_stdout(io.StringIO()):
            return budgets.check_offline(plain, site, plain, large or site, self.LIMITS)

    def test_a_site_inside_every_row_passes(self):
        with tempfile.TemporaryDirectory() as temp:
            self.assertEqual(self.check(*self.sites(temp)), [])

    def test_an_oversized_worker_names_its_row_and_size(self):
        with tempfile.TemporaryDirectory() as temp:
            failures = self.check(*self.sites(temp, worker=os.urandom(7000)))
            self.assertIn('sw_kb: lsg-sw.js is 7,000 bytes, over 5,000', failures)
            self.assertTrue(any(f.startswith('sw_gzip_kb: lsg-sw.js') for f in failures), failures)
        with tempfile.TemporaryDirectory() as temp:
            failures = self.check(*self.sites(temp, script=b's' * 2100))
            self.assertEqual(failures, ['script_kb: lsg-offline.js is 2,100 bytes, over 2,000'])

    def test_page_growth_over_the_row_fails(self):
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            (site / 'a.html').write_bytes((site / 'a.html').read_bytes() + b'<!--' + os.urandom(700).hex().encode() + b'-->')
            failures = self.check(plain, site)
            self.assertTrue(any('page_growth_kb: a.html grows' in f for f in failures), failures)

    def test_a_missing_or_stray_file_fails(self):
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            (site / 'lsg-sw.js').unlink()
            self.assertEqual(self.check(plain, site), ['lsg-sw.js: missing from the build with :lsg/offline true'])
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            (plain / 'lsg-offline.js').write_bytes(b'x')
            self.assertEqual(self.check(plain, site), ['lsg-offline.js: written without :lsg/offline'])

    def test_search_files_and_growth_with_the_garden(self):
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            (site / 'lsg-search-titles.json').write_bytes(b'[]')
            self.assertIn('search files differ from the build without :lsg/offline', self.check(plain, site))
        with tempfile.TemporaryDirectory() as temp:
            plain, site = self.sites(temp)
            other = Path(temp) / 'other'
            shutil.copytree(site, other)
            (other / 'a.html').write_bytes((other / 'a.html').read_bytes() + b'<!--y-->')
            self.assertTrue(any('when the garden gains' in f for f in self.check(plain, site, other)))

    def test_the_key_lands_in_the_config(self):
        with tempfile.TemporaryDirectory() as temp:
            garden = Path(temp)
            (garden / 'logseq').mkdir()
            (garden / 'logseq' / 'config.edn').write_text('{:a 1}\n', encoding='utf-8')
            budgets.with_offline_key(garden)
            self.assertEqual((garden / 'logseq' / 'config.edn').read_text(encoding='utf-8'), '{:a 1 :lsg/offline true}\n')

    def test_build_ms_is_above_the_measured_noise_of_a_whole_build(self):
        # As [install]: the same code measured -236 to +219 ms across CI runs (issue #614).
        self.assertGreater(metrics.load_budgets()['offline']['build_ms'], 236 + 219)

    def test_the_offline_variant_uses_the_same_paired_rounds(self):
        results = {'copy without key': {'seconds': [20.0, 20.1, 19.9]}, 'offline': {'seconds': [21.2, 21.3, 21.1]}}
        self.assertEqual(build_bench.key_failure(results, 'offline', 1000),
                         'offline: the key adds 1200 ms to the build, over 1000 (build_ms)')


class PublishBenchTest(unittest.TestCase):
    BUDGET = {'slowdown_pct': 20, 'unknown_cpu_slowdown_pct': 100}
    CORPUS = {'name': 'gitpa-sized', 'digest': 'abc'}

    def row(self, warm, cpu='Model A', runner='github-actions', digest='abc'):
        return {'corpus': {'name': 'gitpa-sized', 'digest': digest}, 'warm_s': warm,
                'environment': {'runner': runner, 'cpu': cpu}}

    def limit(self, rows, cpu='Model A'):
        return publish_bench.limit_for(rows, self.CORPUS, {'runner': 'github-actions', 'cpu': cpu}, self.BUDGET)[0]

    def test_rows_on_the_same_processor_set_a_tight_limit(self):
        rows = [self.row(10), self.row(11), self.row(30, cpu='Model B')]
        self.assertAlmostEqual(self.limit(rows), 13.2)

    def test_another_processor_falls_back_to_the_slowest_row_with_the_wide_allowance(self):
        rows = [self.row(10), self.row(30, cpu='Model B')]
        self.assertAlmostEqual(self.limit(rows, cpu='Model C'), 60)

    def test_rows_for_another_corpus_or_runner_are_ignored(self):
        rows = [self.row(10, digest='other'), self.row(10, runner='local')]
        self.assertIsNone(self.limit(rows))

    def test_parts_cover_every_file_once(self):
        self.assertEqual([publish_bench.part(r) for r in (
            'tmux.html', '_refs/p-1-linked-1.html.gz', 'assets/a.png', 'lsg-search-titles-1.json', '_graph/p/1.json',
            'lsg-site.css', '_pages/list.json', 'flashcards/decks/all.json')],
            ['page_html', '_refs', 'assets', 'search', '_graph', 'other', 'other', 'other'])
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            for route, size in (('a.html', 10), ('b.html', 20), ('_refs/x.html.gz', 5), ('lsg-site.css', 7)):
                (site / route).parent.mkdir(parents=True, exist_ok=True)
                (site / route).write_bytes(b'x' * size)
            parts = publish_bench.site_parts(site)
            self.assertEqual(list(parts), list(publish_bench.PARTS))
            self.assertEqual(sum(p['files'] for p in parts.values()), publish_bench.output_size(site)[0])
            self.assertEqual(parts['page_html']['files'], 2)
            self.assertEqual(parts['_refs']['files'], 1)

    def test_size_budgets_name_the_part_over_budget(self):
        limits = {'site_mb': 550, 'page_html_mb': 200, 'refs_mb': 100}
        parts = {'page_html': {'files': 1, 'mb': 170.0}, '_refs': {'files': 1, 'mb': 120.0}}
        row = {'corpus': {'name': 'encode-garden'}, 'output': {'files': 2, 'mb': 470.0, 'parts': parts}}
        self.assertEqual(publish_bench.check_size(row, limits),
                         ['encode-garden: _refs/ 120.0 MB exceeds its 100 MB budget'])
        parts['_refs']['mb'] = 80.0
        self.assertEqual(publish_bench.check_size(row, limits), [])
        row['output']['mb'] = 600.0
        self.assertEqual(publish_bench.check_size(row, limits), ['encode-garden: site 600.0 MB exceeds its 550 MB budget'])
        # The generated garden has no size budget.
        self.assertEqual(publish_bench.check_size({**row, 'corpus': {'name': 'gitpa-sized'}}, limits), [])

    def test_search_shard_budget_names_the_total(self):
        limits = {'shards_total_gzip_mb': 3}
        row = {'corpus': {'name': 'encode-garden'}, 'search': {'shards': 2, 'shards_gzip_mb': 3.2, 'largest_shard_gzip_kb': 60}}
        self.assertEqual(publish_bench.check_search(row, limits),
                         ['encode-garden: search shards 3.200 MB gzip exceed their 3 MB budget'])
        row['search']['shards_gzip_mb'] = 2.8
        self.assertEqual(publish_bench.check_search(row, limits), [])
        # Rows recorded before the shard total have no search entry.
        self.assertEqual(publish_bench.check_search({'corpus': {'name': 'encode-garden'}}, limits), [])

    def test_check_peak_uses_the_budget_of_the_system(self):
        row = {'corpus': {'name': 'encode-garden'}, 'peak_mb': 3000}
        limits = {'encode_garden_peak_mb_linux': 2800, 'encode_garden_peak_mb_macos': 4000}
        self.assertEqual(publish_bench.check_peak(row, limits, 'linux'),
                         ['encode-garden: peak memory 3,000 MB exceeds its 2,800 MB budget (encode_garden_peak_mb_linux)'])
        self.assertEqual(publish_bench.check_peak(row, limits, 'darwin'), [])
        self.assertEqual(publish_bench.check_peak({**row, 'corpus': {'name': 'gitpa-sized'}}, limits, 'linux'), [])
        # The recorded GitHub runner figure after reference-only pages fits the real budget.
        self.assertEqual(publish_bench.check_peak({**row, 'peak_mb': 2373}, metrics.load_budgets()['publication'], 'linux'), [])

    def test_the_sample_garden_has_gitpas_shape(self):
        rng = sample_garden.random.Random(sample_garden.SEED)
        words = sample_garden.vocabulary(rng)
        titles = sample_garden.titles(rng, words)
        self.assertEqual(len(titles), sample_garden.PAGES)
        self.assertEqual(len(set(titles)), sample_garden.PAGES)
        # Every namespace parent is a page of its own.
        for title in titles:
            if '/' in title:
                self.assertIn(title.rsplit('/', 1)[0], titles)

    def test_the_sample_gardens_homepage_lists_fifteen_public_episodes(self):
        with tempfile.TemporaryDirectory() as temp:
            garden = Path(temp) / 'garden'
            sample_garden.generate(garden)
            home = garden / 'pages' / sample_garden.file_name(sample_garden.HOMEPAGE)
            self.assertIn('#+BEGIN_QUERY', home.read_text(encoding='utf-8'))
            episodes = [p.read_text(encoding='utf-8') for p in (garden / 'pages').glob('*.md')
                        if 'logseq-entity:: [[Logseq/Entity/Podcast/Episode]]' in p.read_text(encoding='utf-8')]
            self.assertEqual(len(episodes), 15)
            self.assertTrue(all('public:: true' in text for text in episodes))
            dates = [line for text in episodes for line in text.splitlines() if line.startswith('podcast-published-at::')]
            self.assertEqual(len(set(dates)), 15)
        self.assertEqual(publish_bench.CORPUS_OPTIONS['gitpa-sized'], ['--homepage', sample_garden.HOMEPAGE])


class SiteSizeTest(unittest.TestCase):
    def test_site_size_section_lists_both_builds_and_marks_parts_over_budget(self):
        with tempfile.TemporaryDirectory() as temp:
            run = Path(temp)
            for route, size in (('site/a.html', 3_000_000), ('site/_refs/a-linked-1.html.gz', 2_000_000),
                                ('logseq/index.html', 1_000_000), ('logseq/static/js/db.gz', 500_000)):
                (run / route).parent.mkdir(parents=True, exist_ok=True)
                (run / route).write_bytes(b'x' * size)
            sizes = perf.site_sizes(run)
            self.assertEqual(sizes['logseq'], {'files': 2, 'mb': 1.5})
            self.assertEqual((sizes['lsg']['files'], sizes['lsg']['mb']), (2, 5.0))
            limits = {'site': {'site_mb': 10, 'page_html_mb': 2, 'refs_mb': 10}}
            text = '\n'.join(perf.site_size_markdown(sizes, limits))
            self.assertIn('| logseq | Whole site | 2 | 1.5 |', text)
            self.assertIn('| lsg | Whole site | 2 | 5.0 |', text)
            self.assertIn('| lsg | Page HTML at the site root | 1 | **3.0** |', text)
            self.assertIn('| lsg | `_refs/` | 1 | 2.0 |', text)


class MetricsTest(unittest.TestCase):
    def test_gzip_size(self):
        data = b'tmux ' * 1000
        self.assertEqual(metrics.gzip_size(data), len(gzip.compress(data, 6)))

    def test_summaries(self):
        self.assertEqual(metrics.median([3, None, 1, 2]), 2)
        self.assertIsNone(metrics.median([None]))
        self.assertEqual(metrics.percentile(list(range(1, 101)), 0.95), 95)
        self.assertEqual(metrics.percentile([5], 0.95), 5)
        loads = [{'title_ms': 30, 'data_before_title': 10}, {'title_ms': 10, 'data_before_title': 30},
                 {'title_ms': 20, 'data_before_title': 20}]
        self.assertEqual(metrics.summarize_loads(loads)['title_ms'], 20)

    def test_completion_latencies(self):
        # The second key's input was replaced before a render showed it; the render of `tmu` answers it.
        keys, values = [0, 300, 600], ['t', 'tm', 'tmu']
        completions = [(40, 't'), (700, 'tmu')]
        self.assertEqual(metrics.completion_latencies(keys, values, completions), [40, 400, 100])
        self.assertEqual(metrics.completion_latencies([0], ['x'], [(10, 'y')]), [None])

    def test_keystroke_fetches(self):
        resources = [(10, 'lsg-search-shard-a.json', 5000), (20, 'lsg-search-chunk-b.json', 3000),
                     (320, 'lsg-search-chunk-c.json', 1000)]
        self.assertEqual(metrics.keystroke_fetches([0, 300, 600], resources, perf.SHARD_FILE),
                         [{'bytes': 8000, 'shard': True}, {'bytes': 1000, 'shard': False},
                          {'bytes': 0, 'shard': False}])
        # A key typed while an earlier key's shard is still loading waits for it, so it is cold.
        loading = [(10, 'lsg-search-shard-a.json', 5000, 450), (320, 'lsg-search-chunk-c.json', 1000, 400)]
        self.assertEqual(metrics.keystroke_fetches([0, 300, 600], loading, perf.SHARD_FILE),
                         [{'bytes': 5000, 'shard': True}, {'bytes': 1000, 'shard': True},
                          {'bytes': 0, 'shard': False}])

    def test_keystroke_latencies(self):
        keys = [0, 300, 600]
        changes = [50, 120, 650]
        self.assertEqual(metrics.keystroke_latencies(keys, changes), [120, None, 50])

    def test_over_budget(self):
        limits = {'phone': {'data_before_title_kb': 100, 'title_ms': 1500}}
        self.assertEqual(metrics.over_budget('lsg', 'phone', 'data_before_title', 150_000, limits),
                         'data_before_title_kb = 100')
        self.assertIsNone(metrics.over_budget('lsg', 'phone', 'data_before_title', 90_000, limits))
        self.assertIsNone(metrics.over_budget('logseq', 'phone', 'title_ms', 90_000, limits))
        self.assertIsNone(metrics.over_budget('lsg', 'phone', 'fcp_ms', 90_000, limits))

    def test_committed_budgets(self):
        loaded = metrics.load_budgets()
        # Site plugins (published-plugin-host); the proposal's budgets.
        # First-party plugins (first-party-plugins) add two rows and one table per plugin.
        self.assertEqual(loaded.pop('plugins'), {'host_gzip_kb': 4, 'added_bytes_per_page': 0,
                                                 'navigation_ms_phone': 50, 'listener_growth': 0,
                                                 'page_overhead_gzip_kb': 0.5, 'garden_growth_kb': 0,
                                                 'ableton-set': {'script_styles_gzip_kb': 4, 'page_growth_gzip_kb': 2,
                                                                 'phone_heap_growth_mb': 0.5, 'build_ms_per_page': 0.05},
                                                 'page-maturity': {'script_styles_gzip_kb': 1.5,
                                                                   'page_growth_gzip_kb': 0.5,
                                                                   'phone_heap_growth_mb': 0.1,
                                                                   'build_ms_per_page': 0.05},
                                                 'podcast-episode': {'script_styles_gzip_kb': 8,
                                                                     'page_growth_gzip_kb': 4,
                                                                     'phone_heap_growth_mb': 1,
                                                                     'build_ms_per_page': 0.05},
                                                 'sequence-header': {'script_styles_gzip_kb': 1.5,
                                                                     'page_growth_gzip_kb': 0.5,
                                                                     'phone_heap_growth_mb': 0.2,
                                                                     'build_ms_per_page': 0.05}})
        # Installable gardens (installable-gardens); the design's budgets.
        self.assertEqual(loaded.pop('install'), {'page_growth_kb': 0.5, 'page_growth_gzip_kb': 0.3, 'script_kb': 1.5,
                                                 'script_gzip_kb': 1, 'manifest_kb': 1, 'icon_kb': 256,
                                                 'build_ms': 1000})
        # Offline reading (offline-reading); the design's budgets, with build_ms sized as [install]'s.
        self.assertEqual(loaded.pop('offline'), {'sw_kb': 5, 'sw_gzip_kb': 2, 'script_kb': 2, 'script_gzip_kb': 1,
                                                 'page_growth_kb': 0.6, 'page_growth_gzip_kb': 0.3,
                                                 'nav_overhead_ms': 50, 'memory_growth_mb': 2, 'cache_pages': 250,
                                                 'cache_mb': 32, 'build_ms': 1000})
        # Build plugins (build-time-contributions); the proposal's budgets.
        self.assertEqual(loaded.pop('build_plugins'), {'derived_rows_gzip_kb': 30,
                                                       'in_process_blocks_ms_per_page': 0.05,
                                                       'process_pages_ms_per_page': 0.1,
                                                       'process_blocks_ms_per_page': 0.3,
                                                       'peak_memory_growth_pct': 15})
        # Publication speed (publication-speed); the design's tolerances.
        self.assertEqual(loaded.pop('publication'), {'slowdown_pct': 20, 'unknown_cpu_slowdown_pct': 100,
                                                         'encode_garden_peak_mb_linux': 2700, 'encode_garden_peak_mb_macos': 3900})
        # Site size (published-site-size); the design's budgets.
        self.assertEqual(loaded.pop('site'), {'site_mb': 600, 'page_html_mb': 260, 'refs_mb': 115,
                                              'inline_script_kb': 1.5, 'build_slowdown_pct': 10})
        # Reference-only pages (published-reference-only-pages); the design's budgets.
        self.assertEqual(loaded.pop('reference_only'), {
            'page_kb': 12, 'page_gzip_kb': 4, 'unlinked_files_per_page': 1, 'unlinked_total_mb': 15,
            'linked_total_mb': 10, 'search_engine_baseline_kb': 15.533, 'search_engine_growth_kb': 10.8,
            'build_slowdown_pct': 10})
        self.assertEqual(set(loaded), {'desktop', 'phone', 'shell', 'journals', 'outline', 'inline', 'code', 'search',
                                       'transclusion', 'references', 'all_pages', 'hierarchy', 'sidebar', 'graph', 'media',
                                       'slides', 'queries', 'flashcards', 'loading', 'advanced_queries'})
        self.assertEqual(loaded['loading'], {'build_slowdown_pct': 5})
        self.assertEqual(set(loaded['flashcards']), {'script_kb', 'styles_gzip_kb', 'deck_gzip_kb',
                                                     'card_batch_gzip_kb', 'deck_page', 'deck_page_growth_gzip_kb',
                                                     'open_ms_desktop', 'open_ms_phone', 'review_heap_mb',
                                                     'build_slowdown_pct'})
        self.assertEqual(set(loaded['queries']), {'script_kb', 'styles_gzip_kb', 'in_page_gzip_kb',
                                                  'fragment_gzip_kb', 'open_ms_desktop', 'open_ms_phone',
                                                  'open_heap_mb', 'build_slowdown_pct'})
        self.assertEqual(loaded['advanced_queries'], {'page_growth_gzip_kb': 3, 'script_added_kb': 0,
                                                      'styles_added_gzip_kb': 0, 'view_max_kb': 128,
                                                      'step_limit_millions': 20, 'eval_ms': 500,
                                                      'limit_hit_s': 2, 'build_slowdown_pct': 10})
        self.assertEqual(set(loaded['slides']), {'script_gzip_kb', 'open_ms_desktop', 'step_ms_desktop', 'deck_heap_mb'})
        self.assertEqual(loaded['shell']['script_kb'], 6.9)
        self.assertEqual(set(loaded['graph']), {'data_gzip_kb', 'script_kb', 'worker_kb', 'first_frame_ms_desktop',
                                                'first_frame_ms_phone', 'heap_mb', 'frame_ms_phone',
                                                'page_graph_fragment_gzip_kb', 'page_graph_open_ms_desktop',
                                                'page_graph_open_ms_phone', 'build_slowdown_pct'})
        self.assertEqual(set(loaded['all_pages']), {'paging_page_gzip_kb', 'growth_kb', 'script_gzip_kb',
                                                    'list_gzip_kb', 'sort_heap_mb', 'search_ms_desktop',
                                                    'search_ms_phone', 'build_slowdown_pct'})
        self.assertEqual(set(loaded['hierarchy']), {'inline_rows', 'styles_gzip_kb', 'script_baseline_kb',
                                                    'script_growth_kb', 'fragment_gzip_kb', 'root_growth_kb',
                                                    'scroll_heap_mb', 'build_slowdown_pct'})
        self.assertEqual(set(loaded['references']), {'script_kb', 'styles_gzip_kb', 'fragment_kb',
                                                     'open_ms_desktop', 'open_ms_phone', 'open_heap_mb',
                                                     'filter_ms', 'build_slowdown_pct'})
        self.assertEqual(set(loaded['transclusion']), {'styles_gzip_kb'})
        self.assertEqual(set(loaded['code']), {'styles_gzip_kb', 'largest_page_baseline_gzip_kb',
                                               'page_growth_gzip_kb', 'build_slowdown_pct'})
        self.assertEqual(set(loaded['outline']), {'script_kb', 'styles_gzip_kb', 'zoom_ms_desktop', 'zoom_ms_phone'})
        self.assertEqual(set(loaded['shell']), {'script_kb', 'frame_kb'})
        self.assertEqual(set(loaded['journals']), {'script_kb', 'scroll_heap_mb', 'build_slowdown_pct'})
        self.assertEqual(set(loaded['search']), {
            'bootstrap_kb', 'titles_gzip_kb', 'titles_decoded_mb', 'shard_gzip_kb', 'chunk_gzip_kb',
            'keystroke_gzip_kb', 'dialog_ms_desktop', 'dialog_ms_phone', 'first_results_ms_desktop',
            'first_results_ms_phone', 'cold_keystroke_ms_desktop', 'cold_keystroke_ms_phone', 'heap_growth_mb',
            'warm_open_desktop_ms', 'warm_open_phone_ms', 'build_slowdown_pct', 'shards_total_gzip_mb'})
        for profile in budgets.profiles(loaded).values():
            self.assertEqual(set(profile), {'data_before_title_kb', 'script_before_title_kb', 'title_ms',
                                            'peak_heap_mb', 'search_p95_ms'})


class QueriesBudgetTest(unittest.TestCase):
    def test_query_boxes(self):
        one = '<div class="custom-query" data-lsg-query="q1"><div class="th">x</div><div>y</div></div>'
        collapsed = '<details class="custom-query lsg-query-collapsed"><summary>t</summary><div></div></details>'
        self.assertEqual(budgets.query_boxes(f'<li>{one}</li><p>{collapsed}</p>'), [one, collapsed])
        self.assertEqual(budgets.query_boxes('<p>no query</p>'), [])

    def test_query_fragment_names(self):
        self.assertTrue(budgets.QUERY_FRAGMENT.search('p-0123-q2-1.html'))
        self.assertTrue(budgets.QUERY_FRAGMENT.search('p-0123-q2-alt-3.html'))
        self.assertFalse(budgets.QUERY_FRAGMENT.search('p-0123-linked-1.html'))


class FlashcardsBudgetTest(unittest.TestCase):
    def test_without_deck_widgets(self):
        widget = ('<div class="cards-review" data-lsg-deck="d1"><div class="cards-title">x</div>'
                  '<div class="cards-first"><div>y</div></div></div>')
        empty = '<div class="cards-review cards-empty"><code>Cards: z</code></div>'
        page = (f'<link rel="stylesheet" href="lsg-flashcards-widget.css"><link rel="stylesheet" href="p.css">'
                f'<p>a</p>{widget}<p>b</p>{empty}')
        self.assertEqual(budgets.without_deck_widgets(page), '<link rel="stylesheet" href="p.css"><p>a</p><p>b</p>')
        self.assertEqual(budgets.without_deck_widgets('<p>no deck</p>'), '<p>no deck</p>')

    def test_flashcards_checks(self):
        limits = {'script_kb': 1, 'styles_gzip_kb': 1, 'deck_gzip_kb': 1, 'card_batch_gzip_kb': 1,
                  'deck_page': 'Tools/Flashcards', 'deck_page_growth_gzip_kb': 1}
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            self.assertIn('missing from the build', budgets.check_flashcards(site, [], limits)[0])
            (site / 'flashcards' / 'decks').mkdir(parents=True)
            (site / 'flashcards' / 'cards').mkdir()
            (site / 'lsg-flashcards.js').write_text('x' * 1001)
            (site / 'lsg-flashcards.css').write_text('a{}')
            (site / 'flashcards' / 'decks' / 'all.json').write_text('{}')
            (site / 'flashcards' / 'cards' / '0.html').write_text('<p>card</p>')
            (site / common.lsg_route('Tools/Flashcards')).write_text(
                '<div class="cards-review" data-lsg-deck="d1"><p>x</p></div>')
            (site / 'p-other.html').write_text('<script src="lsg-flashcards.js"></script>')
            failures = budgets.check_flashcards(site, ['p-other.html'], limits)
            self.assertEqual(len(failures), 2)
            self.assertTrue(failures[0].startswith('lsg-flashcards.js: 1,001 exceeds 1,000'))
            self.assertIn('p-other.html: links lsg-flashcards.js', failures[1])
            (site / 'lsg-flashcards.js').write_text('x')
            self.assertEqual(budgets.check_flashcards(site, [], limits), [])


class MediaBudgetTest(unittest.TestCase):
    def test_placeholder_sizes(self):
        one = '<div class="lsg-video" data-provider="youtube"><a class="lsg-video-play" href="x"></a></div>'
        self.assertEqual(budgets.placeholder_sizes(f'<p>{one}</p>{one}'), [len(one), len(one)])
        self.assertEqual(budgets.placeholder_sizes('<p>no video</p>'), [])

    def test_player_hosts(self):
        self.assertTrue(perf.is_player_host('i.ytimg.com'))
        self.assertTrue(perf.is_player_host('www.youtube.com'))
        self.assertFalse(perf.is_player_host('pbs.twimg.com'))
        self.assertFalse(perf.is_player_host('notyoutube.com'))

    def test_media_budget_keys(self):
        loaded = metrics.load_budgets()
        self.assertLessEqual({'script_kb', 'styles_gzip_kb', 'placeholder_kb', 'timestamp_page_growth_gzip_kb',
                              'third_party_requests_before_click'}, set(loaded['media']))


class PerfMergeTest(unittest.TestCase):
    def test_shared_ready_and_completion_are_explicit(self):
        self.assertIn('[open]', perf.SEARCH['lsg']['ready'])
        self.assertEqual(perf.SEARCH['lsg']['complete'], 'data-lsg-search-complete')
        self.assertEqual(perf.SEARCH['lsg']['drawn'], 'data-lsg-search-drawn')

    def test_initial_search_budget_includes_module_and_deferred_scripts(self):
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            (site / 'lsg-search-start-test.mjs').write_text('x' * 100)
            (site / 'deferred.js').write_text('x' * 100)
            (site / 'index.html').write_text('<script type="module" src="lsg-search-start-test.mjs"></script><script defer src="deferred.js"></script>')
            self.assertEqual(len(budgets.check_search(site, {'bootstrap_kb': 2}, {'desktop': {'script_before_title_kb': .15}})), 1)
            self.assertEqual(budgets.check_search(site, {'bootstrap_kb': 2}, {'desktop': {'script_before_title_kb': .3}}), [])
            # A page without the page-property start-up counts it, as in a garden that shows properties.
            self.assertEqual(len(budgets.check_search(site, {'bootstrap_kb': 2}, {'desktop': {'script_before_title_kb': .3}},
                                                      properties_start=101)), 1)

    def test_initial_search_budget_counts_all_pages(self):
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            (site / 'lsg-search-start-test.mjs').write_text('x' * 100)
            (site / 'lsg-all-pages.js').write_text('x' * 300)
            (site / 'pages.html').write_text('<script defer src="lsg-all-pages.js"></script>')
            failures = budgets.check_search(site, {'bootstrap_kb': 2}, {'desktop': {'script_before_title_kb': .2}})
            self.assertEqual([f.split(':')[0] for f in failures], ['pages.html'])


    def search_row(self, **changes):
        row = {'profile': 'phone', 'build': 'lsg', 'dialog_ms': 50, 'first_results_ms': 900, 'cold_p95_ms': 400,
               'warm_p95_ms': 40, 'keystroke_bytes_max': 90_000, 'warm_open_ms': 30, 'heap_growth': 9_000_000,
               'eager_search_requests': 0, 'warm_open_requests': 0, 'keystrokes': 4, 'unchanged': 0,
               'p50_ms': 20, 'p95_ms': 300, 'cold_keystrokes': 1, 'first_open_transfer': 200_000}
        return {**row, **changes}

    def test_standalone_validation_rejects_missing_completion_and_values_over_budget(self):
        limits = metrics.load_budgets()
        report = {'search': [self.search_row(), {**self.search_row(), 'build': 'logseq', 'cold_p95_ms': 9000}]}
        self.assertEqual(perf.search_failures(report, limits), [])
        for changes in ({'unchanged': 1}, {'cold_p95_ms': None}, {'cold_p95_ms': 1200},
                        {'keystroke_bytes_max': 250_000}, {'heap_growth': 40_000_000}, {'eager_search_requests': 1}):
            report['search'][0] = self.search_row(**changes)
            self.assertTrue(perf.search_failures(report, limits), changes)
        report['search'][0] = {'profile': 'desktop', 'build': 'lsg', 'error': 'not ready'}
        self.assertTrue(perf.search_failures(report, limits))

    def test_search_markdown_marks_lsg_values_over_budget(self):
        results = {'search': [self.search_row(cold_p95_ms=1200),
                              {**self.search_row(cold_p95_ms=9000), 'build': 'logseq'}]}
        text = '\n'.join(perf.search_markdown(results, metrics.load_budgets()))
        self.assertIn('| phone | lsg | 50 | 900 | 200.0 | 1 | **1,200** | 40 | 90.0 | 9.0 |', text)
        self.assertIn('| phone | logseq | 50 | 900 | 200.0 | 1 | 9,000 |', text)

    def test_search_markdown_lists_each_query_and_its_first_result(self):
        latencies = [100, None, 1200]
        fetches = [{'bytes': 60_000, 'shard': True}, {'bytes': 0, 'shard': False}, {'bytes': 5_000, 'shard': False}]
        summary = perf.query_summary(latencies, fetches)
        self.assertEqual(summary, {'keystrokes': 3, 'unchanged': 1, 'p95_ms': 1200, 'last_ms': 1200,
                                   'cold_keystrokes': 1, 'bytes': 65_000})
        query = {'query': 'deno deploy', 'first_result': 'Deno Deploy', **summary}
        results = {'search': [self.search_row(queries=[query]),
                              {**self.search_row(queries=[{**query, 'first_result': None}]), 'build': 'logseq'}]}
        text = '\n'.join(perf.search_markdown(results, metrics.load_budgets()))
        self.assertIn('| `deno deploy` | phone | lsg | 3 | 1 | **1,200** | 1,200 | 1 | 65.0 | `Deno Deploy` |', text)
        self.assertIn('| `deno deploy` | phone | logseq | 3 | 1 | 1,200 | 1,200 | 1 | 65.0 | – |', text)

    def test_build_over_budget(self):
        limits = {'journals': {'build_slowdown_pct': 20}, 'search': {'build_slowdown_pct': 25}}
        builds = {(True, True): 13.0, (False, True): 12.0, (True, False): 10.0}
        self.assertTrue(perf.build_over_budget((True, True), builds, limits))
        builds[(True, False)] = 11.0
        self.assertFalse(perf.build_over_budget((True, True), builds, limits))
        self.assertFalse(perf.build_over_budget((True, False), builds, limits))

    def test_baseline_slowdown_uses_the_latest_feature_budget(self):
        self.assertEqual(perf.baseline_slowdown_budget(metrics.load_budgets()), 10)
        self.assertEqual(perf.baseline_slowdown_budget({'code': {'build_slowdown_pct': 20}}), 20)
        self.assertIsNone(perf.baseline_slowdown_budget({}))

    def test_keeps_rows_of_builds_not_measured(self):
        kept = [{'page': 'tmux', 'profile': 'desktop', 'build': 'logseq', 'title_ms': 15000},
                {'page': 'tmux', 'profile': 'desktop', 'build': 'lsg', 'title_ms': 40}]
        measured = [{'page': 'tmux', 'profile': 'desktop', 'build': 'lsg', 'title_ms': 30}]
        merged = perf.merge(kept, measured, ['lsg'], ('page', 'profile', 'build'))
        self.assertEqual([(r['build'], r['title_ms']) for r in merged], [('logseq', 15000), ('lsg', 30)])


class PerformancePageTest(unittest.TestCase):
    """perf.py --record writes the Performance page as Logseq outline Markdown."""

    def page(self, *sections):
        lines = list(perf.PAGE_HEAD)
        for name in sections:
            lines += [f'\t- ## {name}', f'\t\t- {name} text.', '\t\t- | A |', '\t\t  | --- |']
        return lines

    def names(self, lines):
        return [line.removeprefix('\t- ## ') for line in lines if line.startswith('\t- ## ')]

    def test_outline_nests_blocks_under_headings_and_keeps_tables_in_one_block(self):
        lines = ['# Performance', '', '- measured: 2026-10-26', '', 'Medians.', '', '## Page loads', '',
                 '| A | B |', '| --- | ---: |', '| x | **1** |', '', 'After the table.']
        self.assertEqual(perf.outline(lines), [
            '- # Performance', '\t- measured: 2026-10-26', '\t- Medians.', '\t- ## Page loads',
            '\t\t- | A | B |', '\t\t  | --- | ---: |', '\t\t  | x | **1** |', '\t\t- After the table.'])

    def test_whole_report_takes_the_page_head(self):
        text = perf.page_text(['# Performance', '', '- measured: 2026-10-26', '', '## Page loads', '', '| A |'])
        lines = text.splitlines()
        self.assertEqual(lines[:len(perf.PAGE_HEAD)], perf.PAGE_HEAD)
        self.assertEqual(lines[len(perf.PAGE_HEAD):], ['\t- measured: 2026-10-26', '\t- ## Page loads', '\t\t- | A |'])
        self.assertTrue(perf.PAGE_HEAD[-1].startswith('\t  id:: '))

    def test_a_section_is_replaced_in_place(self):
        lines = perf.replace_sections(self.page('Search', 'Video embeds', 'Queries'), ['Video embeds'],
                                      ['', '## Video embeds', '', 'New.'])
        self.assertEqual(self.names(lines), ['Search', 'Video embeds', 'Queries'])
        self.assertIn('\t\t- New.', lines)
        self.assertNotIn('\t\t- Video embeds text.', lines)

    def test_a_new_section_goes_before_the_named_section_or_at_the_end(self):
        lines = perf.replace_sections(self.page('Right sidebar on tmux', 'Graph view'), ['View as slides'],
                                      ['', '## View as slides', '', 'Slides.'], before=['Graph view'])
        self.assertEqual(self.names(lines), ['Right sidebar on tmux', 'View as slides', 'Graph view'])
        lines = perf.replace_sections(self.page('Search'), ['Plugins'], ['', '## Plugins', '', 'Plugins.'])
        self.assertEqual(self.names(lines), ['Search', 'Plugins'])
        self.assertEqual(lines[-1], '\t\t- Plugins.')

    def test_search_sections_keep_the_sections_after_them(self):
        page = self.page('Graph view', 'Search index', 'Search', 'Search latency per keystroke', 'Video embeds')
        lines = perf.replace_sections(page, perf.SEARCH_SECTIONS,
                                      ['', '## Search', '', 'One.', '', '## Search latency per keystroke', '', 'Two.'])
        self.assertEqual(self.names(lines), ['Graph view', 'Search', 'Search latency per keystroke', 'Video embeds'])

    def test_sections_are_recorded_on_a_new_page(self):
        with tempfile.TemporaryDirectory() as temp:
            page = Path(temp) / 'page.md'
            original = perf.PERFORMANCE_PAGE
            perf.PERFORMANCE_PAGE = page
            try:
                perf.record_sections(['Queries'], ['', '## Queries', '', 'Queries.'])
            finally:
                perf.PERFORMANCE_PAGE = original
            self.assertEqual(page.read_text(encoding='utf-8').splitlines(),
                             perf.PAGE_HEAD + ['\t- ## Queries', '\t\t- Queries.'])

    def test_a_whole_report_keeps_the_sections_it_does_not_write(self):
        page = self.page('Page loads', 'Right sidebar on tmux', 'Search', 'Plugins')
        page.insert(len(perf.PAGE_HEAD), '\t- measured: 2026-10-26')
        report = ['# Performance', '', '- measured: 2026-11-09', '', '## Page loads', '', 'New loads.', '',
                  '## Site size', '', 'New size.', '', '## Search', '', 'New search.']
        lines = perf.whole_report(page, report)
        self.assertEqual(lines[:len(perf.PAGE_HEAD) + 1], perf.PAGE_HEAD + ['\t- measured: 2026-11-09'])
        self.assertNotIn('\t- measured: 2026-10-26', lines)
        self.assertEqual(self.names(lines), ['Page loads', 'Site size', 'Right sidebar on tmux', 'Search', 'Plugins'])
        self.assertIn('\t\t- New loads.', lines)
        self.assertNotIn('\t\t- Page loads text.', lines)
        self.assertIn('\t\t- Right sidebar on tmux text.', lines)
        self.assertIn('\t\t- Plugins text.', lines)

    def test_committed_page_has_the_head_and_a_heading_block_per_section(self):
        lines = perf.PERFORMANCE_PAGE.read_text(encoding='utf-8').splitlines()
        self.assertEqual(lines[:len(perf.PAGE_HEAD)], perf.PAGE_HEAD)
        names = self.names(lines)
        for name in ['Page loads', 'Right sidebar on tmux', 'View as slides', *perf.GRAPH_SECTIONS,
                     *perf.SEARCH_SECTIONS, 'Video embeds', 'Queries', 'Plugins']:
            self.assertIn(name, names)
            self.assertIsNotNone(perf.section_span(lines, name))
        for line in lines[len(perf.PAGE_HEAD):]:
            self.assertRegex(line, r'^\t+(- |  \|)')


class AdvancedQueriesPerfTest(unittest.TestCase):
    BUILD = {'proxy_s': 16.0, 'all_pages_s': 16.1, 'repeat': 10, 'proxy_render_ms': 5000.0,
             'all_pages_render_ms': 5100.0, 'repeat_render_ms': 6000.0, 'runaway_render_ms': 5500.0,
             'baseline_s': 16.0, 'logseq_s': 150.0}

    def report(self, **build):
        page = {'page': perf.ADVANCED_PAGE, 'profile': 'phone', 'build': 'lsg', 'title_ms': 400, 'rows_ms': 200,
                'rows': 6, 'data_before_title': 15_000, 'script_before_title': 13_000, 'peak_heap': 2e6, 'heap': 1e6}
        search = {'profile': 'phone', 'build': 'lsg', 'keystrokes': 36, 'p50_ms': 28, 'p95_ms': 325,
                  'cold_p95_ms': 416, 'warm_p95_ms': 47}
        return {'loads': 3, 'pages': [page], 'search': [search], 'build': {**self.BUILD, **build}}

    def test_a_querys_cost_is_the_render_growth_divided_by_the_repeats(self):
        self.assertEqual(perf.advanced_costs(self.BUILD), (100.0, 50.0))

    def test_values_within_budget_pass_and_a_slow_query_fails(self):
        budgets = metrics.load_budgets()
        self.assertEqual(perf.advanced_queries_failures(self.report(), budgets), [])
        failures = perf.advanced_queries_failures(self.report(repeat_render_ms=11_000.0), budgets)
        self.assertEqual(len(failures), 1)
        self.assertIn('eval_ms', failures[0])
        text = '\n'.join(perf.advanced_queries_markdown(self.report(repeat_render_ms=11_000.0), budgets))
        self.assertIn('costs **600** ms', text)

    def test_the_repeated_page_holds_one_description_and_ten_queries(self):
        text = perf.repeated_queries(perf.ADVANCED_ALL_PAGE)
        self.assertEqual(text.count('#+BEGIN_QUERY'), perf.ADVANCED_REPEAT)
        self.assertEqual(text.count('Every page, sorted'), 1)


class GraphTest(unittest.TestCase):
    LIMITS ={'data_gzip_kb': 1, 'script_kb': 1, 'worker_kb': 1, 'page_graph_fragment_gzip_kb': 1}

    def site(self, temp, data=100, neighbourhood=b'{}', page='<html>tmux</html>'):
        site = Path(temp)
        (site / '_graph/p').mkdir(parents=True)
        (site / '_graph/default.bin').write_bytes(os.urandom(data))
        (site / '_graph/p/0000000000000000.json').write_bytes(neighbourhood)
        for name in ('lsg-graph.js', 'lsg-graph.css', 'lsg-graph-worker.js'):
            (site / name).write_text('x')
        (site / 'graph.html').write_text('<script src="lsg-graph.js"></script>')
        (site / 'tmux.html').write_text(page)
        return site

    def test_graph_files_within_budget(self):
        with tempfile.TemporaryDirectory() as temp:
            site = self.site(temp)
            self.assertEqual(budgets.check_graph(site, ['graph.html', 'tmux.html'], self.LIMITS), [])
            self.assertEqual(budgets.graph_sizes(site)['neighbourhoods'], 1)

    def test_graph_files_over_budget_and_pages_that_load_them(self):
        with tempfile.TemporaryDirectory() as temp:
            site = self.site(temp, data=2000, neighbourhood=os.urandom(2000),
                             page='<script src="lsg-graph.js"></script>')
            failures = budgets.check_graph(site, ['graph.html', 'tmux.html'], self.LIMITS)
            self.assertEqual(len(failures), 3, failures)
            self.assertTrue(any('_graph/default.bin' in f for f in failures))
            self.assertTrue(any('tmux.html: loads graph data' in f for f in failures))

    def test_lsg_route_matches_the_publisher(self):
        self.assertEqual(common.lsg_route('tmux'), 'p-424036ef4353ec8f.html')

    def test_graph_markdown_marks_values_over_budget(self):
        report = {
            'graph': [{'profile': 'phone', 'build': 'lsg', 'first_frame_ms': 3500, 'pan_p95_ms': 20,
                       'peak_heap': 10e6, 'worker_loaded': False, 'data_transfer': 400_000}],
            'page_graph': [{'page': 'tmux', 'profile': 'desktop', 'open_ms': 120, 'file': 'p/x.json'}],
            'sizes': {'data': 400_000, 'script': 11_000, 'worker': 2_700, 'largest_neighbourhood': (85_000, 'x.json'),
                      'neighbourhoods': 3},
            'build': {'seconds': 15.0, 'baseline_seconds': 10.0, 'baseline': '/tmp/lsg'},
        }
        text = '\n'.join(perf.graph_markdown(report, metrics.load_budgets()))
        self.assertIn('| phone | lsg | **3,500** | 20 | 10.0 | 400 | no |', text)
        self.assertIn('| desktop | logseq | 2,291,000 |', text)
        self.assertIn('| tmux | desktop | 120 | `p/x.json` |', text)
        self.assertIn('**15.0** seconds', text)

    def test_sidebar_markdown_marks_values_over_budget(self):
        cards = [{'type': 'page', 'title': 'GitHub/Star', 'ms': 400, 'transfer': 11_300},
                 {'type': 'refs', 'title': 'Block references', 'ms': 30, 'transfer': 61_000}]
        row = {'profile': 'desktop', 'cards': cards, 'p95_ms': 400, 'heap': 2.2e6}
        sizes = {'script': 6_200, 'oversized': [(88_100, 'Big|Page')]}
        text = '\n'.join(perf.sidebar_markdown(row, sizes, metrics.load_budgets()))
        self.assertIn('| desktop | 2 | **400** | 2.2 | 6.2 | **61.0** |', text)
        self.assertIn('| GitHub/Star | page | **400** | 11.3 |', text)
        self.assertIn('| Block references | refs | 30 | **61.0** |', text)
        self.assertIn('`Big|Page` (88.1 KB gzip)', text)
        error = '\n'.join(perf.sidebar_markdown({'profile': 'desktop', 'error': 'TimeoutError: x'}, sizes, {}))
        self.assertIn('Not measured: TimeoutError: x', error)

    def test_block_ref_href_prefers_listed_pages_and_names_same_page_links(self):
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            self.assertIsNone(common.block_ref_href(site))
            (site / 'p-1.html').write_text('<a class="block-ref-link" href="p-9.html#block-a">x</a>', encoding='utf-8')
            (site / 'p-2.html').write_text('<a class="block-ref-link" href="#block-b">y</a>', encoding='utf-8')
            self.assertEqual(common.block_ref_href(site), 'p-9.html#block-a')
            self.assertEqual(common.block_ref_href(site, ['p-2.html']), 'p-2.html#block-b')


class BudgetCheckTest(unittest.TestCase):
    limits = {'desktop': {'data_before_title_kb': 100, 'script_before_title_kb': 16}}

    def test_within_budget(self):
        sizes = {'p-1.html': (20_000, 5_000, 8_000)}
        self.assertEqual(budgets.check(sizes, dict(sizes), self.limits), [])

    def test_sidebar(self):
        limits = {'script_gzip_kb': 6, 'card_fetch_gzip_kb': 60}
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            self.assertEqual(budgets.check_sidebar(site, [], limits), ['lsg-sidebar.js: missing from the build'])
            (site / 'lsg-sidebar.js').write_text('x', encoding='utf-8')
            (site / 'p-1.html').write_text('<main>page</main>', encoding='utf-8')
            (site / 'p-2.html').write_text('<script src="lsg-sidebar.js"></script>', encoding='utf-8')
            failures = budgets.check_sidebar(site, ['p-1.html', 'p-2.html'], limits)
        self.assertEqual(failures, ['p-2.html: requests lsg-sidebar.js before the sidebar is used'])

    def test_slides(self):
        limits = {'script_gzip_kb': 6}
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            self.assertEqual(budgets.check_slides(site, [], limits), ['lsg-slides.js: missing from the build'])
            (site / 'lsg-slides.js').write_text('x', encoding='utf-8')
            (site / 'p-1.html').write_text('<button data-lsg-slides>View as slides</button>', encoding='utf-8')
            (site / 'p-2.html').write_text('<script src="lsg-slides.js"></script>', encoding='utf-8')
            failures = budgets.check_slides(site, ['p-1.html', 'p-2.html'], limits)
        self.assertEqual(failures, ['p-2.html: requests lsg-slides.js before a Slides card renders'])

    def test_page_grows_with_garden(self):
        failures = budgets.check({'p-1.html': (20_000, 5_000, 8_000)}, {'p-1.html': (20_500, 5_100, 8_000)},
                                 self.limits)
        self.assertEqual(len(failures), 1)
        self.assertIn('grew from 20,000 to 20,500', failures[0])

    def test_over_budget(self):
        failures = budgets.check({'p-1.html': (900_000, 150_000, 20_000)}, {'p-1.html': (900_000, 150_000, 20_000)},
                                 self.limits)
        self.assertEqual(len(failures), 2)

    def test_journals_script_and_home_page(self):
        with tempfile.TemporaryDirectory() as temp:
            small, older = Path(temp) / 'small', Path(temp) / 'older'
            for site, home in ((small, 'x' * 100), (older, 'x' * 120)):
                site.mkdir()
                (site / budgets.JOURNALS_SCRIPT).write_text('y' * 50, encoding='utf-8')
                (site / 'index.html').write_text(home, encoding='utf-8')
            failures = budgets.check_journals(small, older, {'script_kb': 0.04})
            self.assertEqual(len(failures), 2)
            self.assertIn('index.html: size changed from 100 to 120', failures[1])
            self.assertEqual(budgets.check_journals(small, small, {'script_kb': 4}), [])
            garden = Path(temp) / 'garden'
            (garden / 'journals').mkdir(parents=True)
            budgets.add_older_journals(garden, 3)
            self.assertEqual(sorted(p.name for p in (garden / 'journals').iterdir()),
                             ['2000_01_01.md', '2000_01_02.md', '2000_01_03.md'])

    def test_outline_script_and_styles(self):
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            styles = site / 'outline.css'
            styles.write_text('.outline{}' * 50, encoding='utf-8')
            self.assertEqual(budgets.check_outline(site, {'script_kb': 8, 'styles_gzip_kb': 1.5}, styles),
                             ['lsg-outline.js: missing from the build'])
            (site / budgets.OUTLINE_SCRIPT).write_text('x' * 100, encoding='utf-8')
            self.assertEqual(budgets.check_outline(site, {'script_kb': 8, 'styles_gzip_kb': 1.5}, styles), [])
            failures = budgets.check_outline(site, {'script_kb': 0.05, 'styles_gzip_kb': 0.001}, styles)
            self.assertEqual(len(failures), 2)

    def test_inline_styles_and_largest_page_growth(self):
        with tempfile.TemporaryDirectory() as temp:
            styles = Path(temp) / 'inline.css'
            styles.write_text('.tag{}' * 20, encoding='utf-8')
            limits = {'styles_gzip_kb': 1, 'largest_page_baseline_gzip_kb': 7, 'largest_page_growth_kb': 2}
            pages = {'p-1.html': (100, 8_000, 0), 'p-2.html': (100, 6_000, 0)}
            self.assertEqual(budgets.check_inline(pages, limits, styles), [])
            pages['p-2.html'] = (100, 9_500, 0)
            failures = budgets.check_inline(pages, {**limits, 'styles_gzip_kb': 0.001}, styles)
            self.assertEqual(len(failures), 2)
            self.assertIn('p-2.html', failures[1])

    def test_code_styles_and_largest_code_page_growth(self):
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            styles = site / 'code.css'
            styles.write_text('.cm-keyword{}' * 20, encoding='utf-8')
            (site / 'p-1.html').write_text('<div class="cp__fenced-code-block"></div>', encoding='utf-8')
            (site / 'p-2.html').write_text('<p>no code</p>', encoding='utf-8')
            limits = {'styles_gzip_kb': 1.5, 'largest_page_baseline_gzip_kb': 8, 'page_growth_gzip_kb': 10}
            pages = {'p-1.html': (100, 9_000, 0), 'p-2.html': (100, 30_000, 0)}
            self.assertEqual(budgets.check_code(site, pages, limits, styles), [])
            pages['p-1.html'] = (100, 18_500, 0)
            failures = budgets.check_code(site, pages, {**limits, 'styles_gzip_kb': 0.001}, styles)
            self.assertEqual(len(failures), 2)
            self.assertIn('p-1.html', failures[1])
            self.assertEqual(budgets.check_code(site, {'p-2.html': pages['p-2.html']}, limits, styles),
                             ['no fixture page has fenced code'])

    def test_transclusion_styles_and_an_embedding_fixture(self):
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            styles = site / 'transclusion.css'
            styles.write_text('.block-ref{}' * 20, encoding='utf-8')
            (site / 'p-1.html').write_text('<div class="embed-page" data-level="1"></div>', encoding='utf-8')
            (site / 'p-2.html').write_text('<p>no embed</p>', encoding='utf-8')
            self.assertEqual(budgets.check_transclusion(site, ['p-1.html', 'p-2.html'], {'styles_gzip_kb': 1}, styles), [])
            failures = budgets.check_transclusion(site, ['p-2.html'], {'styles_gzip_kb': 0.001}, styles)
            self.assertEqual(len(failures), 2)
            self.assertEqual(failures[1], 'no fixture page has an embed')

    def test_references_script_styles_and_fragments(self):
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            styles = site / 'references.css'
            styles.write_text('.references{margin-top:24px}', encoding='utf-8')
            limits = {'script_kb': 1, 'styles_gzip_kb': 1, 'fragment_kb': 1}
            self.assertEqual(budgets.check_references(site, limits, styles),
                             ['lsg-references.js: missing from the build'])
            (site / 'lsg-references.js').write_text('x' * 500, encoding='utf-8')
            (site / '_refs').mkdir()
            self.assertEqual(budgets.check_references(site, limits, styles),
                             ['no fixture page has a compressed Linked References fragment'])
            (site / '_refs' / 'p-1-linked-1.html.gz').write_bytes(gzip.compress(b'<p>small</p>'))
            self.assertEqual(budgets.check_references(site, limits, styles), [])
            # Files are measured as stored: 3,000 bytes of HTML that compress well stay within 1,000
            # as a compressed fragment, but not as a readable Hierarchy file.
            (site / '_refs' / 'p-2-linked-1.html.gz').write_bytes(gzip.compress(b'<p>a</p>' * 400))
            (site / '_refs' / 'p-3-hierarchy-1.html').write_text('<p>a</p>' * 400, encoding='utf-8')
            failures = budgets.check_references(site, limits, styles)
            self.assertEqual(failures, ['_refs/p-3-hierarchy-1.html: 3,200 as stored exceed 1,000'])

    def test_inline_styles_and_scripts(self):
        theme = '<script data-lsg-theme-script>' + 'a' * 700 + '</script>'
        page = (f'<head>{theme}<script defer src="lsg-theme.js"></script><link rel="stylesheet" href="lsg-site.css">'
                '<script data-lsg-dialogue-start>' + 'd' * 900 + '</script>'
                '<script type="application/json" data-lsg-page>' + 'j' * 900 + '</script></head>'
                '<body><script data-lsg-fragments>' + 'f' * 400 + '</script></body>')
        self.assertEqual(budgets.inline_parts(page), (0, 1100))
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            (site / 'ok.html').write_text(page, encoding='utf-8')
            (site / 'styled.html').write_text('<style>p{}</style>' + page, encoding='utf-8')
            (site / 'heavy.html').write_text(page.replace('a' * 700, 'a' * 1200), encoding='utf-8')
            failures = budgets.check_inline_parts(site, ['ok.html', 'styled.html', 'heavy.html'],
                                                  {'inline_script_kb': 1.5})
            self.assertEqual(failures, ['styled.html: 1 inline <style> element',
                                        'heavy.html: inline scripts 1,600 exceed 1,500'])

    def test_all_pages_paging_growth_script_and_list(self):
        limits = {'desktop': {'data_before_title_kb': 100, 'script_before_title_kb': 16},
                  'phone': {'data_before_title_kb': 100, 'script_before_title_kb': 16},
                  'all_pages': {'paging_page_gzip_kb': 1, 'growth_kb': 1, 'script_gzip_kb': 1, 'list_gzip_kb': 1}}
        with tempfile.TemporaryDirectory() as temp:
            small, large = Path(temp) / 'small', Path(temp) / 'large'
            for site, rows in ((small, 40), (large, 40)):
                (site / '_pages').mkdir(parents=True)
                (site / 'pages.html').write_text('<tr></tr>' * rows, encoding='utf-8')
                (site / budgets.ALL_PAGES_SCRIPT).write_text('x' * 100, encoding='utf-8')
                (site / budgets.ALL_PAGES_LIST).write_text('[]', encoding='utf-8')
            (small / 'pages-2.html').write_text('<p>small</p>', encoding='utf-8')
            (small / 'p-1.html').write_text('<p>page</p>', encoding='utf-8')
            self.assertEqual(budgets.check_all_pages(small, large, limits), [])
            self.assertEqual(budgets.site_pages(small), ['p-1.html'])
            (small / 'pages-3.html').write_bytes(os.urandom(3000))
            (large / 'pages.html').write_text('<tr></tr>' * 400, encoding='utf-8')
            (small / 'p-1.html').write_text(f'<script src="{budgets.ALL_PAGES_SCRIPT}"></script>', encoding='utf-8')
            failures = budgets.check_all_pages(small, large, limits)
            self.assertEqual(len(failures), 3, failures)
            self.assertIn('pages-3.html', failures[0])
            self.assertIn('grew', failures[1])
            self.assertIn('loaded outside All pages', failures[2])

    def test_hierarchy_rows_styles_script_fragments_and_grown_root(self):
        with tempfile.TemporaryDirectory() as temp:
            temp = Path(temp)
            styles = temp / 'references.css'
            styles.write_text('.references{margin-top:24px}.namespaces{margin:12px 24px}', encoding='utf-8')
            self.assertEqual(budgets.hierarchy_styles(styles), '.namespaces{margin:12px 24px}')
            self.assertEqual(budgets.hierarchy_styles(styles, hierarchy=False), '.references{margin-top:24px}')
            limits = {'inline_rows': 2, 'styles_gzip_kb': 1, 'script_baseline_kb': 0.4, 'script_growth_kb': 0.1,
                      'fragment_gzip_kb': 1, 'root_growth_kb': 0.1}
            sites = {}
            for name, rows, root in (('site', 2, 0), ('smaller', 2, 100), ('larger', 2, 150)):
                site = sites[name] = temp / name
                (site / '_refs').mkdir(parents=True)
                (site / 'p-1.html').write_text('<section class="page-hierarchy references"><ul>'
                                               + '<li>r</li>' * rows + '</ul></section>', encoding='utf-8')
                (site / 'p-00000000000000aa.html').write_text('x' * root, encoding='utf-8')
                (site / 'pages.html').write_text('<main><ul><li><a href="p-00000000000000aa.html">Grown</a></li></ul></main>',
                                                 encoding='utf-8')
                (site / '_refs' / 'p-grown-hierarchy-1.html').write_text('<li>r</li>', encoding='utf-8')
            (sites['site'] / 'lsg-references.js').write_text('x' * 450, encoding='utf-8')
            self.assertEqual(budgets.check_hierarchy(sites['site'], sites['smaller'], sites['larger'], limits, styles), [])
            (sites['site'] / 'p-2.html').write_text('<section class="page-hierarchy"><li>' * 3, encoding='utf-8')
            (sites['larger'] / 'p-00000000000000aa.html').write_text('x' * 300, encoding='utf-8')
            (sites['site'] / 'lsg-references.js').write_text('x' * 600, encoding='utf-8')
            (sites['smaller'] / '_refs' / 'p-big-hierarchy-1.html').write_bytes(os.urandom(3000))
            failures = budgets.check_hierarchy(sites['site'], sites['smaller'], sites['larger'], limits, styles)
            self.assertEqual(len(failures), 4, failures)

    def test_shell_script_and_frame(self):
        with tempfile.TemporaryDirectory() as temp:
            small, large = Path(temp) / 'small', Path(temp) / 'large'
            for site, script in ((small, 'x' * 100), (large, 'x' * 101)):
                site.mkdir()
                (site / budgets.SHELL_SCRIPT).write_text(script, encoding='utf-8')
                (site / 'p-1.html').write_text('<body>' + 'y' * 200 + '<main>body</main>', encoding='utf-8')
            self.assertEqual(budgets.frame_size(small, 'p-1.html'), 206)
            failures = budgets.check_shell(small, large, ['p-1.html'], {'script_kb': 0.05, 'frame_kb': 0.1})
            self.assertEqual(len(failures), 3)
            self.assertEqual(budgets.check_shell(small, small, ['p-1.html'], {'script_kb': 6, 'frame_kb': 6}), [])

    def search_site(self, temp, shard_text):
        """A format version 5 search publication with one title, one shard and one chunk."""
        site = Path(temp)
        files = {'titles': '{"format_version": 5, "pages": [["tmux", [], "p-1.html"]]}',
                 'shard': shard_text,
                 'chunk': '{"format_version": 5, "blocks": [["p-1.html", "source-block-1", "tmux", []]]}'}
        for kind, text in files.items():
            (site / f'lsg-search-{kind}-{kind}0000.json').write_text(text, encoding='utf-8')
        (site / 'lsg-search-manifest.json').write_text(
            '{"format_version": 5, "urls": "digest", "revision": "r", "titles": "titles0000", "blocks": 1, "counts": [1], "chunk_starts": [0], '
            '"chunks": ["chunk0000"], "shards": {"tm": "shard0000"}}', encoding='utf-8')
        return site

    def test_reference_only_budgets_name_the_oversized_page(self):
        limits = metrics.load_budgets()['reference_only']
        with tempfile.TemporaryDirectory() as temp:
            site, grown, search = (Path(temp) / name for name in ('small', 'grown', 'search'))
            for folder in (site, grown, search):
                (folder / '_refs').mkdir(parents=True)
            pages = [{'title': 'Deno Deploy', 'url': 'p-1.html', 'kind': 'reference'}]
            filler = [{'title': f'Reference Filler Name {n:04d}', 'url': f'p-f{n}.html', 'kind': 'reference'}
                      for n in range(budgets.REFERENCE_FILLER_NAMES)]
            (site / 'lsg-site.json').write_text(json.dumps({'pages': pages}), encoding='utf-8')
            (grown / 'lsg-site.json').write_text(json.dumps({'pages': pages + filler}), encoding='utf-8')
            big = os.urandom(6000).hex()
            (site / 'p-1.html').write_text(big, encoding='utf-8')
            (grown / 'p-1.html').write_text(big, encoding='utf-8')
            for n in (1, 2):
                (site / '_refs' / f'p-1-unlinked-{n}.html.gz').write_bytes(b'')
            (search / 'lsg-search-engine-0.mjs').write_text('x' * 15_500, encoding='utf-8')
            failures = budgets.check_reference_only(site, grown, search, limits)
            self.assertTrue(any(f.startswith('Deno Deploy (p-1.html): ') and 'gzip exceeds 4,000' in f
                                for f in failures), failures)
            self.assertTrue(any('2 Unlinked References files exceed 1' in f for f in failures), failures)
            self.assertFalse(any('changed when' in f or 'grew' in f for f in failures), failures)

    def test_search_index_within_budget(self):
        limits = metrics.load_budgets()['search']
        with tempfile.TemporaryDirectory() as temp:
            site = self.search_site(temp, '{"format_version": 5, "words": [["tmux", "00"]]}')
            self.assertEqual(budgets.check_search_index(budgets.search_index_sizes(site), limits), [])

    def test_oversized_shard_fails_naming_the_shard(self):
        limits = metrics.load_budgets()['search']
        # Random words compress poorly, so the shard is well over the gzip budget.
        words = ', '.join(f'["tm{os.urandom(12).hex()}", "00"]' for _ in range(8000))
        with tempfile.TemporaryDirectory() as temp:
            site = self.search_site(temp, '{"format_version": 5, "words": [' + words + ']}')
            failures = budgets.check_search_index(budgets.search_index_sizes(site), limits)
        self.assertEqual(len(failures), 1)
        self.assertIn("lsg-search-shard-shard0000.json (words starting 'tm'): largest shard", failures[0])
        self.assertIn('exceeds 64,000', failures[0])

    def test_version_2_search_is_rejected(self):
        with tempfile.TemporaryDirectory() as temp:
            (Path(temp) / 'lsg-search-manifest.json').write_text('{"format_version": 2}', encoding='utf-8')
            with self.assertRaisesRegex(ValueError, 'version 2'):
                budgets.search_index_sizes(temp)

    def test_page_sizes_include_blocking_files(self):
        with tempfile.TemporaryDirectory() as temp:
            site = Path(temp)
            (site / 'custom.css').write_text('body{}', encoding='utf-8')
            (site / 'app.js').write_text('let a=1;', encoding='utf-8')
            (site / 'late.js').write_text('let b=2;', encoding='utf-8')
            page = ('<link rel="stylesheet" href="custom.css"><script>let c=3;</script>'
                    '<script src="app.js"></script><script defer src="late.js"></script><h1>T</h1>')
            (site / 'p-1.html').write_text(page, encoding='utf-8')
            raw, _, script = budgets.page_sizes(site, 'p-1.html')
        self.assertEqual(raw, len(page) + len('body{}') + len('let a=1;'))
        self.assertEqual(script, len('let c=3;') + len('let a=1;'))


if __name__ == '__main__':
    unittest.main()
