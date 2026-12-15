"""Test the real catalog module and compile the wxDragon window on any host.

No Mac audio hardware/UI interaction is simulated. --live tests the service
using SONARMUSIC_LIVE_TOKEN from the environment, never written to disk.
"""
from pathlib import Path
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
WORK = ROOT / 'target/sonarmusic-tests'
WORK.mkdir(parents=True, exist_ok=True)
(WORK / 'src').mkdir(exist_ok=True)
(WORK / 'Cargo.toml').write_text('''[package]
name="sonarmusic-tests"
version="0.0.0"
edition="2024"
[workspace]
[dependencies]
serde_json="1.0"
serde={version="1",features=["derive"]}
chrono="0.4"
hex="0.4"
reqwest={version="0.12",features=["blocking","json","rustls-tls"]}
wxdragon="0.9.18"
''', encoding='utf8')
shutil.copyfile(ROOT / 'Cargo.lock', WORK / 'Cargo.lock')
shutil.copyfile(ROOT / 'src/youtube_recovery.lua', WORK / 'src/youtube_recovery.lua')
harness = r'''
#![allow(dead_code)]
use std::sync::{Arc,Mutex};
use wxdragon::prelude::*;
#[path="CORE"] mod sonarmusic;
#[path="PLAYBACK"] mod youtube_playback;
#[path="UI"] mod sonarmusic_window;
#[path="LABELS"] mod result_labels;
const SONARPAD_ROUTE_CLIENT_TOKEN:&str="";
fn record_explicit_cloud_deletions(_: &Settings,_: &Settings){}
#[derive(Clone)] struct Settings {ui_language:String, sonarmusic_search_type:String, last_youtube_save_format:String, sonarmusic_favorites:Vec<serde_json::Value>}
impl Settings {
 fn save(&self) {}
 fn load()->Self{Self{ui_language:"en".into(),sonarmusic_search_type:String::new(),last_youtube_save_format:"mp3".into(),sonarmusic_favorites:vec![]}}
}
#[derive(Clone)] struct AudioDescriptionLaunchContext;
impl AudioDescriptionLaunchContext {fn open_with_input(&self,_:&Dialog,_:std::path::PathBuf){}}
mod audio_description { pub fn menu_label()->String{"Describe".into()} }
struct YoutubeSearchResult {title:String,url:String,is_collection:bool,duration:Option<String>}
fn normalize_ui_language(s:&str)->String{s.into()}
fn show_message_dialog(_: &Frame,_:&str,_:&str){}
fn append_podcast_log(_:&str){}
struct UiStrings {cancel:String, youtube_open_video:String, open:String, youtube_format_label:String, youtube_quality_label:String, youtube_quality_best:String, youtube_quality_standard:String, youtube_save:String}
fn current_ui_strings()->&'static UiStrings{
 static STRINGS:std::sync::OnceLock<UiStrings>=std::sync::OnceLock::new();
 STRINGS.get_or_init(||UiStrings{cancel:"Cancel".into(),youtube_open_video:"Open video".into(),open:"Open".into(),youtube_format_label:"Format".into(),youtube_quality_label:"Quality".into(),youtube_quality_best:"Best".into(),youtube_quality_standard:"Standard".into(),youtube_save:"Save video".into()})
}
const YOUTUBE_SAVE_FORMATS:&[&str]=&["mp3","mp4"];
use std::cell::Cell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use wxdragon::timer::Timer;
fn cancel_window_close(event: &WindowEventData) {event.skip(false);}
struct YoutubeTranscriptionDownload {path:std::path::PathBuf}
fn prompt_youtube_save_path(_: &Dialog,_:&str,_:&str,_:&str)->Result<Option<std::path::PathBuf>,String>{Ok(None)}
fn show_message_subdialog(_: &Dialog,_:&str,_:&str){}
fn youtube_save_completed_message(_: &std::path::Path)->String{String::new()}
fn save_youtube_to_path(_:&str,_:&str,_:&str,path:std::path::PathBuf,_:&AtomicBool)->Result<std::path::PathBuf,String>{Ok(path)}
fn download_youtube_for_transcription(_:&str,_:&str,_:&AtomicBool)->Result<YoutubeTranscriptionDownload,String>{Err(String::new())}
mod media_transcription {
 pub fn action_label()->String{"Transcribe video".into()}
 pub fn open_dialog_with_input(_: &wxdragon::prelude::Dialog,_:Option<std::path::PathBuf>){}
}
fn open_youtube_results_dialog(_: &Dialog,_:&Arc<Mutex<Settings>>,_:Vec<YoutubeSearchResult>,_:Option<()>,_:&AudioDescriptionLaunchContext,_:bool,_:&str){}
'''
harness = harness.replace('PLAYBACK', (ROOT/'src/youtube_playback.rs').as_posix())
harness = harness.replace('CORE', (ROOT/'src/sonarmusic.rs').as_posix())
harness = harness.replace('LABELS', (ROOT/'src/result_labels.rs').as_posix())
harness = harness.replace('UI', (ROOT/'src/sonarmusic_window.rs').as_posix())

# Compile the actual MPV command builder too, with filesystem/UI helpers stubbed.
main_source = (ROOT / 'src/main.rs').read_text(encoding='utf8')
harness += main_source[main_source.index('fn youtube_search_progress_label('):main_source.index('struct YoutubeTranscriptionDownload {')]
command_source = main_source[main_source.index('fn configure_youtube_mpv_command('):main_source.index('fn spawn_youtube_mpv(')]
harness += r"""
mod playback_command_tests {
use crate::{youtube_playback,dailyemotion};
struct Settings {auto_media_bookmark:bool,show_video_during_playback:bool}
thread_local!{static OPTIONS:std::cell::Cell<(bool,bool)>=const{std::cell::Cell::new((false,true))};}
impl Settings {
 fn load()->Self{let (auto_media_bookmark,show_video_during_playback)=OPTIONS.get();Self{auto_media_bookmark,show_video_during_playback}}
}
use std::path::{Path,PathBuf};
use std::process::Command;
const YOUTUBE_MPV_STREAM_FORMAT:&str="18/best[height<=360][ext=mp4]/best[height<=480]/best";

mod podcast_player {pub fn bundled_mpv_executable_path()->Option<std::path::PathBuf>{None}}
fn ytdlp_executable_path()->PathBuf {std::env::current_exe().unwrap()}
fn media_bookmarks_enabled()->bool{false}
fn prepare_mpv_runtime_dirs(_:bool)->Result<PathBuf,String>{
 let path=PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("config");
 std::fs::create_dir_all(&path).map_err(|e|e.to_string())?;
 Ok(path)
}
fn bundled_mpv_input_conf_path()->PathBuf{PathBuf::from("input.conf")}
fn write_mpv_accessibility_script(_:&Path,_:&str,_:Option<&str>)->Result<PathBuf,String>{Ok(PathBuf::from("access.lua"))}
fn append_podcast_log(_:&str){}
fn attach_mpv_accessibility_script(c:&mut Command,p:&Path){c.arg(format!("--script={}",p.display()));}
fn is_youtube_url(s:&str)->bool{s.starts_with("https://www.youtube.com/")}
fn mpv_watch_later_dir()->PathBuf{PathBuf::from("bookmarks")}
fn bundled_ytdlp_candidate(_:&Path)->Option<PathBuf>{None}
fn bundled_deno_candidate(_:&Path)->Option<PathBuf>{None}
""" + command_source + r"""
#[test] fn separated_streams_keep_bookmarks_and_respect_video_setting() {
 for url in ["https://www.youtube.com/watch?v=4K6cvc27_CE","https://www.dailymotion.com/video/x123"] {
  for video in [true,false] {
   OPTIONS.set((true,video));
   let mut media = youtube_playback::Media::from("stream");
   media.audio = video.then(||"original".to_owned());
   let mut c = Command::new("mpv");
   configure_youtube_mpv_command_with_input(&mut c,url,"Title",None,Some(&media)).unwrap();
   let args:Vec<_>=c.get_args().map(|a|a.to_str().unwrap()).collect();
   assert_eq!(args[0],url);
   assert!(args.contains(&"--script-opts-append=sonarpad-youtube-recovery-source=73747265616d"));
   assert!(args.contains(&"--watch-later-options=start"));
   assert_eq!(args.contains(&"--audio-file=original"),video);
   assert_eq!(args.contains(&"--vid=no"),!video);
  }
 }
 OPTIONS.set((false,true));
}
#[test] fn ordinary_youtube_keeps_watch_url() {
 let mut c=Command::new("mpv");configure_youtube_mpv_command(&mut c,"https://www.youtube.com/watch?v=4K6cvc27_CE","Title",None).unwrap();
 let args:Vec<_>=c.get_args().map(|a|a.to_string_lossy().into_owned()).collect();
 assert_eq!(args[0],"https://www.youtube.com/watch?v=4K6cvc27_CE");assert!(!args.iter().any(|a|a=="--ytdl=no"));
}
#[test] fn music_direct_keeps_accessibility_and_disables_extractor() {
 let mut c=Command::new("mpv");configure_youtube_mpv_command_with_input(&mut c,"https://www.youtube.com/watch?v=4K6cvc27_CE","Title",Some(Path::new("test.sock")),Some(&youtube_playback::Media::from("https://rr1.googlevideo.com/videoplayback"))).unwrap();
 let args:Vec<_>=c.get_args().map(|a|a.to_string_lossy().into_owned()).collect();
 assert_eq!(args[0],"https://rr1.googlevideo.com/videoplayback");
 for expected in ["--ytdl=no","--script=access.lua","--input-ipc-server=test.sock","--title=Sonarpad - Title","--aid=auto"] {assert!(args.iter().any(|a|a==expected),"missing {expected}");}
}
}
"""

shared = r"""
fn ytdlp_executable_path()->std::path::PathBuf{"yt-dlp".into()}
fn ytdlp_command(p:&std::path::Path)->std::process::Command {std::process::Command::new(p)}
fn configure_ytdlp_for_current_macos(_: &mut std::process::Command){}
"""
for module in ['direct_catalog','dailyemotion','youtube_save_attempt']:
    shared += '#[path="'+(ROOT/'src'/f'{module}.rs').as_posix()+'"] mod '+module+';\n'
harness += shared

# Type-check the real GUI without linking wxWidgets into a headless test binary.
# This also works on Windows hosts whose cached wxWidgets uses a different CRT.
(WORK/'src/lib.rs').write_bytes(harness.encode('utf8'))
subprocess.run(['cargo', 'check', '--offline', '--tests', '--manifest-path', str(WORK/'Cargo.toml'),
                '--target-dir', str(ROOT/'target')], check=True)
core_header = '#![allow(dead_code)]\nconst SONARPAD_ROUTE_CLIENT_TOKEN:&str="";\n'
core_header += '#[path="' + (ROOT/'src/sonarmusic.rs').as_posix() + '"] mod sonarmusic;\n'
core_header += '#[path="' + (ROOT/'src/youtube_playback.rs').as_posix() + '"] mod youtube_playback;\n'
harness = core_header + "fn append_podcast_log(_: &str) {}\n" + harness[harness.index('mod playback_command_tests {'):]
manifest = (WORK/'Cargo.toml').read_text(encoding='utf8').replace('wxdragon="0.9.18"\n','')
(WORK/'Cargo.toml').write_text(manifest,encoding='utf8')
(WORK/'src/lib.rs').write_bytes(harness.encode('utf8'))
command = ['cargo', 'test', '--offline', '--manifest-path', str(WORK/'Cargo.toml'),
           '--target-dir', str(ROOT/'target'), '--', '--nocapture']
if '--live' in sys.argv:
    command.append('--include-ignored')
subprocess.run(command, check=True)
