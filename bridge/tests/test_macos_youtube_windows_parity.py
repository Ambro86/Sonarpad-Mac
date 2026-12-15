import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
MAIN = (ROOT / 'src' / 'main.rs').read_text(encoding='utf-8')


def block(start: str, end: str) -> str:
    a = MAIN.index(start)
    b = MAIN.index(end, a)
    return MAIN[a:b]


class MacYoutubeWindowsParityTests(unittest.TestCase):
    def test_ytdlp_command_matches_windows_encoding_and_stdin(self):
        b = block('fn ytdlp_command(ytdlp: &Path)', '#[cfg(all(target_os = "macos", target_arch = "x86_64"))]')
        self.assertIn('.arg("--encoding").arg("utf-8")', b)
        self.assertIn('.arg("--js-runtimes")', b)
        self.assertIn('format!("deno:{}", deno.display())', b)
        self.assertIn('command.stdin(Stdio::null())', b)

    def test_macos_uses_deno_bundled_next_to_ytdlp(self):
        b = block('fn bundled_deno_candidate', 'fn ytdlp_executable_path')
        self.assertIn('resources_dir.join("deno")', b)
        self.assertIn('.filter(|deno| deno.is_file())', b)

    def test_internal_resolver_precedes_extractors(self):
        routing = (ROOT / 'src' / 'youtube_playback.rs').read_text(encoding='utf-8')
        self.assertIn('[Source::Internal, Source::Php, Source::Ytdlp]', routing)
        b = block('fn configure_youtube_mpv_command', 'fn spawn_youtube_mpv')
        for expected in ('--ytdl=no', '--audio-file={audio}', '--vid=no', 'YOUTUBE_MPV_STREAM_FORMAT'):
            self.assertIn(expected, b)
        self.assertNotIn('player_client=', b)

    def test_mpv_receives_resolved_url_with_stable_format_options(self):
        b = block('fn configure_youtube_mpv_command', 'fn find_youtube_temp_download')
        self.assertIn('online && allow_bookmarks', b)
        self.assertIn('ytdl_hook-ytdl_path={}', b)
        self.assertIn('js-runtimes=deno:{}', b)
        self.assertIn('18/best[height<=360][ext=mp4]/best[height<=480]/best', MAIN)
        self.assertIn('--aid=auto', b)
        self.assertIn('--audio-channels=stereo', b)
        self.assertNotIn('--no-video', b)
        self.assertNotIn('ytdl://', b)
        self.assertNotIn('try_ytdl_first', b)

    def test_resolved_url_is_passed_to_mpv(self):
        b = block('fn open_youtube_with_windows_flow', 'fn find_youtube_temp_download')
        self.assertIn('sonarmusic::resolve_playback(watch, video)', b)
        self.assertIn('open_youtube_with_mpv_input(url, title, &cancel_requested, direct)', b)

    def test_mac_keeps_opening_progress_and_cancel_only(self):
        b = block('let youtube_pending_playback_open = Arc::clone(', 'let choice_save = choice;')
        self.assertIn('open_youtube_open_progress_dialog', b)
        self.assertIn('Some(Arc::clone(&cancel_requested))', b)
        self.assertIn('open_youtube_with_windows_flow', b)
        opener = block('fn open_youtube_with_windows_flow', 'fn find_youtube_temp_download')
        self.assertNotIn('file-loaded', opener)
        self.assertNotIn('input-ipc-server', opener)

    def test_save_has_no_mac_only_client_profiles(self):
        b = block('fn save_youtube_mp3_with_ffmpeg', 'type YoutubeResultsPayload')
        self.assertNotIn('youtube_save_client_profile_count', b)
        self.assertNotIn('configure_youtube_save_client_profile', b)
        self.assertNotIn('player_client=', b)
        self.assertNotIn('--force-overwrites', b)

    def test_save_uses_windows_selectors(self):
        b = block('fn save_youtube_mp3_with_ffmpeg', 'type YoutubeResultsPayload')
        self.assertIn('bestaudio[ext=m4a]/bestaudio/best', b)
        self.assertIn('best[ext=mp4]/best', b)
        self.assertIn('best[ext=mp4][height<=720]/best[height<=720]/best', b)
        save = block('fn save_youtube_to_path', 'type YoutubeResultsPayload')
        self.assertLess(save.index('sonarmusic::resolve_download'), save.index('ytdlp_log_basic_diagnostics'))
        self.assertLess(save.index('dailyemotion::resolve'), save.index('save_youtube_mp3_with_ffmpeg'))
        self.assertIn('--merge-output-format', b)
        self.assertIn('--progress-template', b)

    def test_dailyemotion_uses_the_sonartube_dialog_and_actions(self):
        self.assertIn("open_youtube_dialog_ready(parent, settings, audio_context, false)", MAIN)
        self.assertIn("open_youtube_dialog_ready(&f_menu, &settings_menu, &audio_context, true)", MAIN)
        search = block("fn open_youtube_dialog_ready(", "struct NewCalendarReminder")
        self.assertIn("settings.dailyemotion_search_type", search)
        self.assertIn("settings.sonartube_search_type", search)
        self.assertIn("open_youtube_results_dialog(", search)
        results = block("fn open_youtube_results_dialog(", "fn open_youtube_dialog(")
        self.assertIn("online_favorites(", results)
        for action in ("save_button", "transcribe_button", "create_audio_description_button"):
            self.assertIn("buttons.add(&" + action, results)
        self.assertEqual(MAIN.count("fn open_youtube_results_dialog("), 1)

    def test_audio_description_still_uses_same_save_wrapper(self):
        b = block('let choice_audio_description = choice;', 'let choice_favorite = choice;')
        self.assertIn('open_youtube_save_progress_dialog', b)
        self.assertIn('save_youtube_to_path(&url, "mp4", &quality, output_path, &cancel)', b)


if __name__ == '__main__':
    unittest.main()
