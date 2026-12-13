-- Shared SonarTube/SonarMusic recovery, in the existing mpv process.
local mp = require 'mp'
local opts = {url = '', source = '', audio = false}
require('mp.options').read_options(opts, 'sonarpad-youtube-recovery')
-- Keep mpv's path stable for watch-later even when the stream URL expires.
if opts.source ~= '' then
    mp.add_hook('on_load', 1, function()
        if opts.source == '' then return end
        local source = opts.source:gsub('%x%x', function(pair)
            return string.char(tonumber(pair, 16))
        end)
        opts.source = ''
        mp.set_property('stream-open-filename', source)
    end)
end

-- Load alternate audio lazily. Keep the existing demuxer and its position.
local tracks, current, switching = {}, 1, false
local function announce(title)
    mp.commandv('script-message', 'sonarpad-announce-track', title)
end
local function switch_audio(step)
    if switching or #tracks < 2 then return end
    local next_index = (current - 1 + step) % #tracks + 1
    local track = tracks[next_index]
    local function select_track(id)
        if tracks[next_index] ~= track then return end
        switching = false
        if id and mp.set_property_number('aid', id) then
            track.aid, current = id, next_index
        end
        announce(tracks[current].title)
    end
    if track.aid then return select_track(track.aid) end
    local function add(url, fallback)
        switching = true
        mp.command_native_async({'audio-add', url, 'select', track.title, track.language},
            function(ok)
                if tracks[next_index] ~= track then return end
                if ok then
                    -- mpv normalizes external filenames and may follow redirects.
                    return select_track(mp.get_property_number('aid'))
                end
                if fallback then return add(fallback) end
                select_track(nil)
            end)
    end
    add(track.hls_url or track.url, track.hls_url and track.url)
end
mp.register_script_message('sonarpad-audio-tracks', function(payload)
    local list = require('mp.utils').parse_json(payload)
    if not list or #list < 2 then return end
    tracks, current, switching = list, 1, false
    for i, t in ipairs(tracks) do
        if t.original then current = i; break end
    end
    tracks[current].aid = mp.get_property_number('aid')
    mp.add_forced_key_binding('Alt+a', 'sonarpad-next-audio', function() switch_audio(1) end)
    mp.add_forced_key_binding('Alt+A', 'sonarpad-prev-audio', function() switch_audio(-1) end)
end)
mp.register_event('end-file', function()
    tracks, switching = {}, false
    mp.remove_key_binding('sonarpad-next-audio')
    mp.remove_key_binding('sonarpad-prev-audio')
end)

if opts.url == '' then return end
local hls = opts.audio and 'bestaudio[protocol^=m3u8]/best[protocol^=m3u8]' or 'bestvideo[protocol^=m3u8][height<=360]+bestaudio[protocol^=m3u8]/best[protocol^=m3u8]'
local ready, reloading, armed = false, false, false
local position, last_position = 0, nil
local progress_at, paused_at = mp.get_time(), nil
local attempts, error_attempts = 0, 0
local media_error = false

local function finished()
    local duration = mp.get_property_number('duration', 0)
    return mp.get_property_native('eof-reached', false) or
        (duration > 0 and position >= duration - 1)
end

local refresh
refresh = function(reason)
    if not armed or reloading or attempts >= 2 then return false end
    if reason ~= 'media-error' and reason ~= 'timeout' and finished() then return false end
    position = math.max(0, mp.get_property_number('time-pos', position))
    attempts = attempts + 1
    reloading, ready = true, false
    mp.msg.info('Sonarpad YouTube recovery: ' .. reason .. ' attempt=' .. attempts)
    local raw = mp.get_property_native('options/ytdl-raw-options', {})
    raw['extractor-args'] = nil
    mp.set_property_native('options/ytdl-raw-options', raw)
    mp.set_property_native('options/audio-files', {})
    mp.set_property('options/ytdl', 'yes')
    mp.set_property('options/ytdl-format', hls)
    -- Canonical URL resolves new signed media URLs and preserves the current position.
    mp.command_native({'loadfile', 'ytdl://' .. opts.url, 'replace', -1,
        {start = tostring(position), pause = 'no'}})
    local attempt = attempts
    mp.add_timeout(60, function()
        if armed and reloading and attempts == attempt and attempts < 2 then
            reloading = false
            refresh('timeout')
        end
    end)
    return true
end

mp.register_event('shutdown', function() armed = false; ready = false end)
mp.register_event('start-file', function()
    ready = false
    media_error = false
    last_position = nil
    progress_at = mp.get_time()
end)
mp.register_event('playback-restart', function()
    ready, reloading = true, false
    progress_at = mp.get_time()

end)
-- The host transfers ownership only after its startup checks succeed.
mp.register_script_message('sonarpad-youtube-recovery-ready', function() armed = true end)
mp.enable_messages('v')
mp.register_event('log-message', function(event)
    local text = (event.text or ''):lower()
    if text:find('got eof with no data before it', 1, true) or
       text:find('http error 403', 1, true) or text:find('http error 500', 1, true) or
       text:find('requested format is not available', 1, true) or
       text:find('no video formats found', 1, true) then
        media_error = true
    end
end)
mp.register_event('end-file', function(event)
    ready, reloading = false, false
    if (event.reason == 'error' or event.reason == 'eof') and media_error and error_attempts < 1 then
        error_attempts = error_attempts + 1
        refresh('media-error')
    end
end)
mp.observe_property('pause', 'bool', function(_, paused)
    if paused then
        paused_at = mp.get_time()
    elseif paused_at then
        local elapsed = mp.get_time() - paused_at
        paused_at = nil
        progress_at = mp.get_time()
        if elapsed >= 600 then refresh('long-pause') end
    end
end)
mp.add_periodic_timer(3, function()
    if not ready or reloading then return end
    if mp.get_property_native('pause', false) then
        progress_at = mp.get_time()
        return
    end
    local current = mp.get_property_number('time-pos')
    if not current then progress_at = mp.get_time(); return end
    position = math.max(0, current)
    if last_position == nil or math.abs(current - last_position) >= 0.5 then
        progress_at = mp.get_time()
    elseif mp.get_time() - progress_at >= 20 then
        refresh('stalled')
    end
    last_position = current
end)
