"""Run real searches and continuations through the production Mac Rust functions."""
from pathlib import Path
import subprocess
ROOT = Path(__file__).resolve().parents[1]
source = (ROOT / 'src/main.rs').read_text(encoding='utf8')
work = ROOT / 'target/youtube-pagination-tests'
(work / 'src').mkdir(parents=True, exist_ok=True)
(work / 'Cargo.toml').write_text('''[package]
name="youtube-pagination-tests"
version="0.0.0"
edition="2024"
[workspace]
[dependencies]
serde_json="1"
chrono="0.4"
url="2"
# Use rustls on this host: Windows Schannel fails the YouTube TLS handshake.
reqwest={version="0.12",default-features=false,features=["blocking","json","rustls-tls"]}
''', encoding='utf8')
(work / 'Cargo.lock').write_bytes((ROOT / 'Cargo.lock').read_bytes())
def item(marker,source=source):
    start=source.index(marker)
    end=source.index('\n}',start)+2
    return source[start:end]+'\n'
code='''#![allow(dead_code)]
use std::collections::HashSet;
use std::time::Duration;
use url::Url;
#[derive(Debug,Clone)] struct YoutubeSearchResult {title:String,url:String,is_collection:bool,duration:Option<String>}
type YoutubeResultsPayload=(Vec<YoutubeSearchResult>,Option<YoutubeSearchContext>);
fn append_podcast_log(_: &str) {}
'''
code += '#[path="'+(ROOT/'src/youtube_search_types.rs').as_posix()+'"] mod youtube_search_types;\n'
code += 'mod youtube_playback {'+item('pub fn direct_watch_url(', (ROOT/'src/youtube_playback.rs').read_text(encoding='utf8'))+'}\n'
code += 'mod sonarmusic {'+item('pub fn locale_pair(', (ROOT/'src/sonarmusic.rs').read_text(encoding='utf8'))+'}\n'
catalog = (ROOT/'src/direct_catalog.rs').read_text(encoding='utf8')
code += 'mod direct_catalog {use serde_json::{Value,json}; use std::time::Duration;\n'
code += item('pub(crate) fn post(',catalog)+item('pub fn browse_collection(',catalog)+'}\n'
code += 'struct Settings{ui_language:String} impl Settings{fn load()->Self{Self{ui_language:"it".into()}}}\n'
for name in ['YoutubeSearchContext' ,'YoutubeContinuation']:
    code += '#[derive(Clone)]\n'+item('struct '+name+' {')
code += '#[derive(Clone,Copy)]\n'+item('enum YoutubeContinuationEndpoint {')
code += item("struct YoutubeParseArgs<'a>")
for name in ['YOUTUBE_SEARCH_LIMIT','YOUTUBE_DIRECT_CLIENT_VERSION','YOUTUBE_COLLECTION_SIZE','YOUTUBE_COLLECTION']:
    start=source.index('const '+name+':')
    code+=source[start:source.index('\n',start)]+'\n'
for name in ['percent_encode','youtube_result_dedup_key','youtube_seen_urls','youtube_filter_seen_results','youtube_direct_client','youtube_direct_fetch_page','find_json_object_after_marker','youtube_extract_initial_data','youtube_extract_quoted_config','youtube_text_value','youtube_renderer_url','youtube_absolute_url','youtube_lockup_views','youtube_collect_direct_results','youtube_find_continuation_token','youtube_direct_context','youtube_parse_direct_page','youtube_direct_search','youtube_direct_next_page','youtube_collection_page','youtube_direct_collection','youtube_collection_videos_url']:
    code += item('fn '+name+'(')
code += '''
#[test]
fn repeated_videos_do_not_use_slots() {
 let mut raw = vec![];
 for i in 0..45 {
  for id in [format!("{i:011}"),format!("Ol5SaA-d16Q&list=PL{i}")] {
   raw.push(YoutubeSearchResult{title:id.clone(),duration:None,is_collection:false,url:format!("https://www.youtube.com/watch?v={id}")});
  }
 }
 let (rows,_) = youtube_filter_seen_results(raw,None,&HashSet::new());
 let expected=youtube_seen_urls(&rows);
 let mut page=youtube_collection_page("channel",rows,None).unwrap();
 let mut seen=HashSet::new();
 for n in [20,20,6] {
  assert_eq!(page.0.len(),n);
  seen.extend(youtube_seen_urls(&page.0));
  if let Some(ctx)=page.1.take(){page=youtube_collection_page("channel",ctx.pending,None).unwrap();}
 }
 assert_eq!(seen,expected);
 assert!(page.1.is_none());
}
#[test]
fn continuation_ignores_search_filter_chips() {
 let data=serde_json::json!({"header":{"chipCloudChipRenderer":{"navigationEndpoint":{"continuationCommand":{"token":"wrong-filter"}}}},"onResponseReceivedCommands":[{"appendContinuationItemsAction":{"continuationItems":[{"continuationItemRenderer":{"continuationEndpoint":{"continuationCommand":{"token":"next-page"}}}}]}}]});
 assert_eq!(youtube_find_continuation_token(&data).as_deref(),Some("next-page"));
 let chips=serde_json::json!({"navigationEndpoint":{"continuationCommand":{"token":"wrong-filter"}}});
 assert!(youtube_find_continuation_token(&chips).is_none());
}
#[test]
fn public_channel() {
 let url="https://www.youtube.com/channel/UCY2qt3dw2TQJxvBrDiYGHdQ";
 let r=youtube_direct_collection(url).unwrap();
 eprintln!("rows={} continuation={}",r.0.len(),r.1.is_some());
 let first=youtube_collection_page(url,r.0,r.1).unwrap();
 assert_eq!(first.0.len(),20);
 let mut ctx=first.1.unwrap();
 let pending=std::mem::take(&mut ctx.pending);
 let second=youtube_collection_page(url,pending,Some(ctx)).unwrap();
 assert_eq!(second.0.len(),20);
 assert!(youtube_seen_urls(&first.0).is_disjoint(&youtube_seen_urls(&second.0)));
}
#[test]
fn live_search_pagination_all_categories() {
 for (kind,query) in [(0,"Pink Floyd"),(1,"Pink Floyd"),(2,"Pink Floyd"),(3,"Pink Floyd"),(4,"python course"),(5,"podcast italiano")] {
  let (first,context)=youtube_direct_search(query,kind).expect("first page");
  assert!(!first.is_empty(),"empty first page for {kind}");
  let mut context=context.expect("first continuation");
  let saved_context=context.clone();
  let mut seen=youtube_seen_urls(&first);
  println!("Mac category {kind}, page 1: {} results",first.len());
  for page in 1..=2 {
   assert_eq!(context.search_type,kind);
   let (results,next)=youtube_direct_next_page(&context).expect("next page");
   println!("Mac category {kind}, page {}: {} results",page+1,results.len());
   assert!(!results.is_empty());
   for result in &results {
    assert!(seen.insert(youtube_result_dedup_key(result)),"duplicate across pages");
    match kind {
     1=>assert!(!result.is_collection),
     2|4|5=>assert!(result.url.contains("list=")),
     3=>assert!(result.is_collection && (result.url.contains("/@") || result.url.contains("/channel/"))),
     _=>{}
    }
   }
   if let Some(next)=next {
    assert_eq!(next.page,page);
    assert_eq!(next.search_type,kind);
    assert!(seen.is_subset(&next.seen_urls));
    context=next;
   } else {panic!("no continuation for category {kind}, page {page}");}
  }
  // Reopening a saved page context must retain its filter and independent seen set.
  assert_eq!(saved_context.page,0);
  assert_eq!(saved_context.search_type,kind);
  assert_eq!(saved_context.seen_urls,youtube_seen_urls(&first));
  let (replayed,_)=youtube_direct_next_page(&saved_context).expect("replay saved context");
  assert!(!replayed.is_empty());
 }
}
'''
# Include transport causes in test failures without logging successful URLs or tokens.
code = code.replace('richiesta YouTube fallita: {err}', 'richiesta YouTube fallita: {err:?}')
(work/'src/lib.rs').write_text(code,encoding='utf8')
subprocess.run(['cargo','test','--offline','--manifest-path',str(work/'Cargo.toml'),'--','--nocapture','--test-threads=1'],check=True)
