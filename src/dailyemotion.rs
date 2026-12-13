//! Public Dailymotion catalog and native HLS playback for DailyEmotion.
use reqwest::{Url, blocking::Client};
use serde_json::{Value, json};
use std::time::Duration;

fn client() -> Result<Client, String> {
    Client::builder()
        .user_agent(concat!("SonarPad/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(18))
        .build()
        .map_err(|e| e.to_string())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|c| c.is_ascii_alphanumeric())
}

pub fn video_id(input: &str) -> Option<String> {
    let url = Url::parse(input).ok()?;
    if !matches!(url.scheme(), "https" | "http")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let path: Vec<_> = url.path_segments()?.collect();
    let raw = match (url.host_str()?, path.as_slice()) {
        ("dai.ly", [id])
        | ("dailymotion.com" | "www.dailymotion.com", ["video", id] | ["embed", "video", id]) => {
            *id
        }
        _ => return None,
    };
    let id = raw.split('_').next()?;
    valid_id(id).then(|| id.to_owned())
}

pub fn channel_id(input: &str) -> Option<String> {
    let url = Url::parse(input).ok()?;
    let id = url.path().strip_prefix("/user/")?;
    (matches!(
        url.host_str(),
        Some("www.dailymotion.com" | "dailymotion.com")
    ) && valid_id(id))
    .then(|| id.to_string())
}

pub fn page(query: &str, channels: bool, number: usize) -> Result<(Vec<Value>, bool), String> {
    let user = channel_id(query);
    let channels = channels && user.is_none();
    let path = match user.as_deref() {
        Some(id) => format!("user/{id}/videos"),
        None if channels => "users".into(),
        None => "videos".into(),
    };
    let mut request = client()?
        .get(format!("https://api.dailymotion.com/{path}"))
        .query(&[
            (
                "fields",
                if channels {
                    "id,screenname"
                } else {
                    "id,title,duration,owner.screenname,created_time,views_total"
                },
            ),
            ("limit", "25"),
        ])
        .query(&[("page", number + 1)]);
    if user.is_none() {
        request = request.query(&[("search", query)]);
    }
    let data: Value = request
        .send()
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.json())
        .map_err(|e| e.without_url().to_string())?;
    let mut rows = Vec::new();
    for row in data["list"].as_array().ok_or("DailyEmotion: list")? {
        let Some(id) = row["id"].as_str().filter(|v| valid_id(v)) else {
            continue;
        };
        let item = if channels {
            json!({
                "kind": "channel", "url": format!("https://www.dailymotion.com/user/{id}"),
                "title": row["screenname"]
            })
        } else {
            json!({
                "kind": "video", "url": format!("https://www.dailymotion.com/video/{id}"),
                "title": row["title"], "duration": row["duration"], "channel": row["owner.screenname"],
                "timestamp": row["created_time"], "view_count": row["views_total"]
            })
        };
        rows.push(item);
    }
    Ok((rows, data["has_more"].as_bool().unwrap_or(false)))
}

use crate::youtube_playback::{AudioTrack, Media, hls_attribute, parse_hls_attributes};

pub fn download_format(quality: &str) -> &'static str {
    if quality == "best" {
        "bestvideo+bestaudio/best"
    } else {
        "bestvideo[height<=720]+bestaudio/best[height<=720]/best"
    }
}

pub const DELETED: &str = "DailyEmotion: video unavailable (410)";
pub fn resolve(id: &str, video: bool, max_height: Option<u64>) -> Result<Media, String> {
    if !valid_id(id) {
        return Err("DailyEmotion: id".into());
    }
    let http = client()?;
    let response = http
        .get(format!(
            "https://www.dailymotion.com/player/metadata/video/{id}"
        ))
        .query(&[("app", "com.dailymotion.neon")])
        .send()
        .map_err(|e| e.without_url().to_string())?;
    if response.status() == reqwest::StatusCode::GONE {
        return Err(DELETED.into());
    }
    let metadata: Value = response
        .error_for_status()
        .and_then(|r| r.json())
        .map_err(|e| format!("DailyEmotion metadata: {}", e.without_url()))?;
    let error = &metadata["error"];
    if error["code"] == "DM002" || error["status_code"] == 410 {
        return Err(DELETED.into());
    }
    let streams = metadata["qualities"]
        .as_object()
        .ok_or("DailyEmotion: qualities")?;
    for entry in streams.values().filter_map(Value::as_array).flatten() {
        let Some(url) = entry["url"].as_str() else {
            continue;
        };
        if !entry["type"]
            .as_str()
            .unwrap_or("")
            .to_ascii_lowercase()
            .contains("mpegurl")
        {
            continue;
        }
        if !Url::parse(url).is_ok_and(|u| {
            u.scheme() == "https"
                && u.host_str().is_some()
                && u.username().is_empty()
                && u.password().is_none()
        }) {
            continue;
        }
        let response = http
            .get(url)
            .send()
            .and_then(|r| r.error_for_status())
            .map_err(|e| format!("DailyEmotion playlist: {}", e.without_url()))?;
        let base = response.url().clone();
        let body = response.text().map_err(|e| e.without_url().to_string())?;
        if !body.trim_start().starts_with("#EXTM3U") {
            continue;
        }

        if let Some(mut media) = playlist_media(&base, &body, video, max_height) {
            media.title = metadata["title"]
                .as_str()
                .unwrap_or("DailyEmotion")
                .to_owned();
            return Ok(media);
        }
    }
    Err("DailyEmotion: HLS".into())
}

fn playlist_media(base: &Url, text: &str, video: bool, max_height: Option<u64>) -> Option<Media> {
    let mut groups = std::collections::HashMap::<String, Vec<AudioTrack>>::new();
    let mut variants = Vec::new();
    let mut pending = None;
    let absolute = |uri: &str| {
        base.join(uri)
            .ok()
            .filter(|u| {
                matches!(u.scheme(), "https" | "http")
                    && u.host_str().is_some()
                    && u.username().is_empty()
                    && u.password().is_none()
            })
            .map(String::from)
    };
    for line in text.lines().map(str::trim) {
        if let Some(raw) = line.strip_prefix("#EXT-X-MEDIA:") {
            let a = parse_hls_attributes(raw);
            if hls_attribute(&a, "TYPE") != Some("AUDIO") {
                continue;
            }
            let Some(group) = hls_attribute(&a, "GROUP-ID") else {
                continue;
            };
            let Some(url) = hls_attribute(&a, "URI").and_then(absolute) else {
                continue;
            };
            let lang = hls_attribute(&a, "LANGUAGE").unwrap_or("");
            let title = hls_attribute(&a, "NAME").unwrap_or(lang);
            groups.entry(group.into()).or_default().push(AudioTrack {
                id: format!("{group}:{title}"),
                language: lang.into(),
                title: title.into(),
                url,
                hls_url: None,
                original: hls_attribute(&a, "DEFAULT") == Some("YES"),
            });
        } else if let Some(raw) = line.strip_prefix("#EXT-X-STREAM-INF:") {
            pending = Some(parse_hls_attributes(raw));
        } else if !line.is_empty()
            && !line.starts_with('#')
            && let Some(a) = pending.take()
            && let Some(url) = absolute(line)
        {
            let height = hls_attribute(&a, "RESOLUTION")
                .and_then(|r| r.split_once('x'))
                .and_then(|(_, v)| v.parse::<u64>().ok())
                .unwrap_or_default();
            let bandwidth = hls_attribute(&a, "AVERAGE-BANDWIDTH")
                .or_else(|| hls_attribute(&a, "BANDWIDTH"))
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or_default();
            let fits = max_height.is_none_or(|h| height <= h);
            variants.push((
                (
                    fits,
                    if fits { height } else { u64::MAX - height },
                    bandwidth,
                ),
                url,
                hls_attribute(&a, "AUDIO").map(str::to_owned),
            ));
        }
    }
    let Some((_, primary, group)) = variants.into_iter().max_by_key(|x| x.0) else {
        return text
            .lines()
            .any(|l| l.trim().starts_with("#EXTINF:"))
            .then(|| Media::from(base.as_str()));
    };
    let mut tracks = group.and_then(|g| groups.remove(&g)).unwrap_or_default();
    let index = tracks
        .iter()
        .position(|t| t.title.to_ascii_lowercase().contains("original"))
        .or_else(|| tracks.iter().position(|t| t.original))
        .unwrap_or(0);
    for (i, t) in tracks.iter_mut().enumerate() {
        t.original = i == index;
    }
    let audio = tracks
        .get(index)
        .map(|a| a.url.clone())
        .filter(|u| u != &primary);
    let (primary, audio) = if video {
        (primary, audio)
    } else {
        (audio.unwrap_or(primary), None)
    };
    Some(Media {
        primary,
        audio,
        tracks,
        ..Media::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn public_urls() {
        assert_eq!(video_id("https://dai.ly/x123").as_deref(), Some("x123"));
        assert_eq!(
            video_id("https://www.dailymotion.com/video/x123_test").as_deref(),
            Some("x123")
        );
        assert!(video_id("https://example.org/video/x123").is_none());
    }
    #[test]
    fn select_group_for_quality_and_audio_only() {
        let base = Url::parse("https://example.org/hls/master.m3u8").unwrap();
        let body = r#"#EXTM3U
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="main",LANGUAGE="en",NAME="English",DEFAULT=YES,URI="en.m3u8"
#EXT-X-MEDIA:TYPE=AUDIO,GROUP-ID="main",LANGUAGE="it",NAME="Italiano, originale",URI="it.m3u8"
#EXT-X-STREAM-INF:BANDWIDTH=400,RESOLUTION=640x360,AUDIO="main"
360.m3u8
#EXT-X-STREAM-INF:BANDWIDTH=1200,RESOLUTION=1920x1080,AUDIO="main"
1080.m3u8"#;
        let media = playlist_media(&base, body, true, Some(720)).unwrap();
        assert!(media.primary.ends_with("/360.m3u8"));
        assert_eq!(media.tracks.len(), 2);
        assert!(
            playlist_media(&base, body, true, None)
                .unwrap()
                .primary
                .ends_with("/1080.m3u8")
        );
        let audio = playlist_media(&base, body, false, None).unwrap();
        assert_eq!(audio.primary, "https://example.org/hls/it.m3u8");
        assert_eq!(media.audio.as_ref(), Some(&audio.primary));
        assert!(audio.audio.is_none());
    }
}
