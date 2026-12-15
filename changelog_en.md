Changelog

Version 0.5.8 - December 15, 2026

1. The first new document is called “Untitled”. Additional documents are numbered starting with “Untitled 2”. Once you close or save all untitled documents, the next one is called “Untitled” again.

2. When you save a file from SonarMusic or SonarTube, the Cancel button now receives focus immediately for easier access with VoiceOver. You can also press Esc to stop the download or conversion.

3. If the Microsoft voice list is incomplete or fails to download, Sonarpad adds the missing voices from its built-in list. You can find Elsa in Settings again.

Version 0.5.7 - December 13, 2026

1. When TMDB identifies an animated film or series, Sonarpad automatically searches AniList. Gemini uses character illustrations to help identify who is on screen. If no reliable match or images are available, audio description continues as usual.
2. The Edit menu offers Undo, Redo, Cut, Copy, Paste and Select All.
3. Podcast browsing and the speech rate, pitch and volume options now use the interface language.
4. Choose Unix (LF) or Windows (CRLF) in Settings when saving text files. Unix is the default. Windows and classic Mac line endings are recognized when opening text.
5. Playback and downloads work again in SonarTube and SonarMusic.
6. Added DailyEmotion. With the same interface as SonarTube, you can search for videos and channels, add them to your favorites, and play or download videos.
7. When creating an audio description, you can give Gemini optional instructions such as “Focus on the clothing” or “Describe the looks the characters exchange.” For a sporting event, try “Focus on the action on the field.” You can also ask for “simpler language” or “a less formal tone.” Leave the field blank for the usual audio description. Sonarpad remembers your instructions when you reopen the app, even if you closed the dialog without starting the audio description. You can edit or clear them at any time.

Version 0.5.6 - November 16, 2026

1. Audio descriptions with TMDB cast and photos: enter a film or series title and an optional year, then choose the production, season and episode. Gemini receives cast names and actor photos as supporting evidence, never as confirmed identities. Saved catalogs retain image links for reuse. For animated content, audio description cannot use this service because it provides photos of voice actors, which would not help identify animated characters. Implementing this system does not guarantee 100% character recognition, as TMDB sometimes does not provide photos for every character in the cast. However, it greatly increases recognition reliability.

2. **New: Gemini voices throughout Sonarpad!** Natural, expressive voices with a human-like sound for creating audiobooks and audio descriptions, reading news, books and documents, and using text-to-speech across the application. Choose Sonarpad AI with your access code or your personal Gemini API key.

3. Cloud sync: added SonarMusic favorites across Windows, Mac and mobile, including songs, albums, artists and playlists. Existing lists are merged and explicit removals are synchronized.

4. Podcasts: automatic bookmarks and listening positions now sync between Windows, Mac and mobile, including episodes played from the Windows cache. Older positions cannot overwrite newer ones; completion and bookmark removal also sync.

Version 0.5.5 - November 12, 2026

Fixed Open in Find places and businesses: the selected place now opens in the editor on the first attempt, with the cursor at the beginning. Also improved search and results dialog handling and pagination.

Fixed opening Cloud sync from the File menu: the synchronization window is now invoked correctly.

Version 0.5.4 - November 11, 2026

- Automatic background sync at startup and while using the app, with batched updates after changes. The cloud window shows the status and last sync time. If the server is unavailable, the app stays usable: no automatic alerts, diagnostic logs and retries with increasing delays.
- Added cloud sync across Windows, Mac and mobile for favorite radio and TV stations, personal news sources and folders, podcasts and SonarTube favorites, with a temporary pairing code. Favorite articles are preserved where supported. Manual sync handles deletions and includes diagnostic logs. Compatible module preferences also sync, including search type, weather city and cutting mode, with separate controls for collections and preferences and a 32 KB preference limit. Simplified setup: first choose whether to start or enter a code; connected devices show sync actions. Options are kept on a separate page. Fixed sync failures caused by the internal Favorite articles entry, which now stays local and is not treated as an RSS feed.

1. SonarTube is the new name for Play audio from streaming, with the same familiar features. YouTube searches can now show All, Videos, Playlists, Channels, Courses or Podcasts. The selection is remembered and does not affect direct links.

2. Faster audio and video transcription on compatible Macs with a new CPU-optimized engine. Native Apple Silicon Macs use Metal acceleration, with automatic CPU recovery if problems occur. Intel Macs and execution under Rosetta use the CPU. Language and model selection, timestamps, progress and cancellation are preserved. Catalina and systems older than macOS 13.3 continue to use the previous engine, which also provides an automatic fallback if problems occur. The new engine downloads its own model on first use and reuses it for subsequent transcriptions.

3. Expanded the radio catalog to make it richer and more complete, with paginated results and duplicate handling.

4. Added Cut media files: trim audio and video files, preview cuts, split files into parts, remove or restore segments and join the parts you keep. You can also rotate video and add an audio track, with separate volume controls for the original audio and the new track, plus optional looping. Improved Cut media file: deleted parts are skipped during seeking and previews and announced as deleted. Added a command area for using keys without Option or Command, F1 help, shortcuts on buttons and spoken part selection. Times are expressed in hours, minutes and seconds, with direct cut adjustments and added-track controls shown only when needed. Save to multiple audio and video formats with a suggested name and localized suffix; confirmation before closing unsaved work or stopping an export. Cut media file: save and reopen Sonarpad projects (.sonarcut) to resume editing without recompressing the file, optional GoldWave keys ([ start, ] end, Delete to remove the selection even in advanced mode), and Clear markers (Option+0, or 0 in the command area), preserving applied cuts and playback position. GoldWave and overwrite preferences are remembered. Export can replace the original after confirmation while keeping a backup; existing destination files are also backed up.

5. Audio descriptions now include recent Windows improvements: an optional setting, off by default, allows descriptions during nonverbal vocalizations only after AI verification, while keeping dialogue protected. Added voice pitch and movie volume, saved in projects, with a mixed preview when adjusting the original volume. Improved interrupted-job recovery, including compatibility chunks: completed analysis, verified vocalizations and visual timestamps are retained. If the prepared video is incompatible, the checkpoint is preserved instead of restarting from scratch.

6. Added Send diagnostics to the Help menu: email the log and a report to the developer, with your name and an optional email address for a reply. There is no need to find the log manually in Application Support.

7. Added Join media files under Tools → Multimedia (Option+Shift+Y): join audio or video files in the chosen order, with buttons to add, remove and reorder files, output format selection, real progress and cancellation. Videos can also be joined into one audio file. Labels aligned with Convert folder, a Folder to convert field separate from its selection button, and localized confirmation dialogs.

8. Added Batch audiobooks under Tools → Reading and content: add documents or a folder, remove queued files, choose the destination folder and MP3, M4B, M4A or WAV. Uses the configured voice and speech settings, creates one audiobook per document, supports per-book subfolders and always protects existing files by adding a number to the name. Includes real progress, cancellation, result summaries and continuation after individual document errors. Reuses Microsoft voice caching and recovery retries.

9. Added Record podcast under Tools → Multimedia: record the microphone, system audio or both, with microphone selection, separate volumes, pause and resume without inserted silence, and MP3, M4A or WAV output. Includes recorded time, VoiceOver announcements, save progress with percentages and localized confirmations before interrupting work. Tracks are preserved if saving fails. System audio requires macOS 13 or later; microphone recording remains available on earlier supported versions, including Catalina.

10. Added support for opening multiple documents and switching with Command+< (Command+> to go back), or from the Window menu. File includes New document and Close document. Each document retains its text, changes and reading position; quitting checks all documents for unsaved changes.

11. Added SonarMusic in Multimedia: search songs, albums, artists, playlists and music videos, with suggestions shown only after typing, result navigation and pagination. Tracks support playback, saving, transcription and AI audio description through the existing media tools.

12. Faster opening of YouTube videos and SonarMusic tracks, with automatic alternatives if the first method fails.

13. Improved audio descriptions: enabling on-screen text reading now also reads end credits that Gemini can identify.

14. Improved audio description timing: fixed an issue where, after long stretches without room for narration, Gemini could keep describing earlier scenes instead of following the current scene.

15. Audio descriptions: if a sentence does not fit the available gap, Sonarpad tries regenerating it with the speech engine at 10% or, if needed, 15% higher speed, checking its actual duration. The speed is saved only for that description and retained for edits, previews and later exports; other sentences remain unchanged.

16. Audio descriptions: reduced the minimum required pause to 1.5 seconds. Sonarpad can now produce more descriptions, including in short pauses that were previously left unused.

17. Audio descriptions: recovery of phrases excluded for lack of space by checking the actual synthesized duration and, if needed, increasing the voice speed by 10% or at most 15%. Previously inserted descriptions and dialogue remain protected; the speed is saved in the project for each recovered phrase.

18. Added the complete German translation of Sonarpad for macOS, including the interface, menus, calendar, audio descriptions, news, multimedia tools and changelog. German is selectable in Settings.

19. Added Find places and businesses in all languages, with international results, descriptions, ratings, review counts, opening hours and websites when available. In the Italian interface it replaces White and Yellow Pages while retaining their results, name search and phone-number search. Other languages offer place and business search only.

20. AI audio descriptions: added “Allow audio descriptions during dialogue and commentary”, disabled by default. This is especially useful for football matches, wrestling and other sporting events where continuous commentary left little or no room for Sonarpad’s descriptions, as well as music videos. When enabled, descriptions can play during speech or singing without overlapping one another. The choice is saved in the project for subsequent edits and regeneration. When disabled, normal dialogue protection remains unchanged.

Version 0.5.2 - October 12, 2026

Edge voices, audio descriptions and reliability

1. A newer Edge connection. Sonarpad now tries the newer Microsoft Edge service first, which successfully produced audio in testing. If it is unavailable, Sonarpad falls back to the previous connection without changing your selected voice.

2. Fewer interruptions. If Edge returns HTTP 403, drops a connection or temporarily refuses a request, Sonarpad tries to recover automatically. For HTTP 429 rate limits, it waits longer and respects any wait time supplied by Microsoft. Stop and Cancel remain available during long operations.

3. Complete sentences, without starting over. Sonarpad waits for the end-of-turn confirmation (`turn.end`) before accepting a sentence. Empty, cut-off or damaged audio is discarded and only that part is tried again. Finished audiobook chunks are kept, and audio descriptions still use up to eight simultaneous syntheses. Additional checks cover Lithuanian voices, voice-dictionary edits and text length.

4. Clearer diagnostics. Logs now show whether the new Edge service or the older fallback actually delivered audio. Opening a connection is not mistaken for successful synthesis.

5. Easier voice previews. Starting a new audio-description voice preview stops the old one, and closing the settings stops the active preview. Reading recovery, audio checks before playback and reuse of completed chunks have also been improved.

6. More dependable audio descriptions. Sonarpad better handles unusual Gemini responses and expired sessions. If a Sonarpad AI generation is already running, it waits for the same request rather than creating a duplicate. Cancelling no longer causes misleading errors.

7. Recovery for tricky media. If video timestamps cause trouble, Sonarpad attempts small repairs only after the normal process fails. More difficult files can be prepared for analysis without losing the original dialogue track. Damaged audio may also be recovered with FFmpeg where possible, while healthy files take the usual path.

8. Another option when descriptions won't fit. If no descriptions can fit the available pauses, Sonarpad can offer a Brief attempt. Only after separate, explicit consent may the final alternative speak over dialogue with automatic volume reduction. The normal analysis process is unchanged.

Version 0.5.0 - September 22, 2026

Audio Description, Tools and batch conversion

1. Brought the latest Windows audio-description engine improvements to macOS, with a more resilient Gemini bridge, better handling of problematic video segments, and more reliable checks during analysis and re-export.

2. “Create AI Audio Description” can now use either “Use my Gemini API key” or “Use Sonarpad AI”. The two credentials are stored independently, so switching modes never deletes the personal key or the Sonarpad AI code.

3. When Sonarpad AI is selected, the current credit is shown in a read-only field, together with controls to reveal the code and request a new one.

4. If a source file contains multiple audio tracks, Sonarpad now asks which track should be analyzed before creating the audio description. The selected track is stored in the project and is reused by later operations.

5. Added an option to recognize important on-screen text and take it into account when generating descriptions.

6. Audio-description creation can now optionally produce a final video containing the audio description in addition to the normal audio output. Container and timestamp handling has also been improved when an alternate output format is required.

7. Improved ducking of the original soundtrack: volume reduction and recovery around narration are now smoother, with gentler pre-duck and release behavior.

8. Added “Reanalyze segment” to the audio-description project editor. It works on the currently selected description and automatically uses the last global AI access mode, matching the Windows behavior.

9. The project editor can now keep edits to several descriptions pending at the same time. Drafts remain available while moving between segments or searching; pressing “Apply” validates and commits them together. If even one description does not fit the available silence, none of the edits are applied and Sonarpad returns to the description that needs correction.

10. Fixed the save path when creating a second audio description without closing the window: selecting a new source now generates a path for the new file instead of keeping the previous one.

11. Added the “Group the Tools menu by category” setting. When enabled, Tools is organized into “Reading and content”, “Multimedia”, and “Utilities”; disabling it restores the flat menu.

12. In the Treccani encyclopedia, the empty results control that appeared before a search has been removed from the accessible interface. It is now shown only when selectable results exist.

13. Added “Convert folder…” under Tools > Multimedia. An entire folder can be batch-converted using the same formats and settings as “Convert media”, for example converting many WMA files to MP3 in one operation.

14. Folder conversion shows per-file progress, suggests a “Converted” subfolder, preserves base filenames, summarizes failures, and protects against accidental overwrites and destination-name collisions.

15. Added a setting, enabled by default, that announces both the current position and the total duration in a natural format when seeking forward or backward through media, for example “1 minute 10 seconds of 1 hour 10 minutes 10 seconds”. When disabled, Sonarpad continues to announce only the current position as in previous versions.

16. During playback, Option+I now announces only the total duration of the current media in a natural format. The shortcut works independently of the setting that adds total duration to seek announcements; live streams are announced as live.

17. In Create audio description with AI, engine and voice no longer occupy the main window. The new “Adjust voice” button opens a dedicated window with engine, voice, speed and volume, plus voice testing; the choices are saved for audio descriptions. If the window is never used, speed and volume continue to inherit the general settings as before.

18. “Play streaming media” now shows each video’s duration together with its title. In “Convert folder”, labels are clearer with “Choose folder to convert” and “Destination folder”; while conversion is running, “Stop conversion” now terminates the active FFmpeg process immediately, removes the partial current output, and prevents subsequent files from starting.

19. Added a fallback safeguard for problematic multichannel sources (for example 5.1, 6.1 or 7.1): the normal pipeline remains unchanged and is used exactly as before; only if the internal WAV is unreadable, has an unexpected format, or contains misaligned PCM frames does Sonarpad automatically rebuild that step as 48 kHz stereo and retry, preventing finalization failures without affecting files that already work.

20. When a single-file or folder conversion starts, VoiceOver now announces “Conversion started”, so users immediately know that the process has begun without moving to the progress indicator.

21. Improved RSS source reliability: if a publisher’s original feed fails or returns no articles, Sonarpad automatically tries a Google News feed restricted to the same publisher site and using the selected News language. The original feed remains stored and keeps priority; the fallback also covers Il Giornale and common technical feed hosts.

22. Fixed an issue on macOS where closing a modified document and choosing “Don’t Save” could show the save prompt a second time. Sonarpad now remembers the confirmation for the current close event and asks only once.


23. “Community news sources” now always shows every source available for the selected language, including sources already present in the library. Already imported sources are marked “Already imported”; selecting one asks whether to replace it. Replacing updates the same entry without creating duplicates and preserves any folder where the user organized it.

24. Added “Go to date” to Podcasts and RaiPlay Sound, following the mobile behavior. In Podcasts the command appears at the top of a podcast submenu only when real feed dates are available; choosing a date shows the complete list of episodes from that day, including episodes beyond the first 30 shown in the menu. RaiPlay Sound now shows a contextual “Go to date” button when dated content is available. Date selectors contain only the available dates, without redundant labels, for cleaner VoiceOver navigation.

25. Added Home and End shortcuts to the media player: Home, or Fn + Left Arrow on MacBooks, jumps to the beginning of the file; End, or Fn + Right Arrow, jumps to 5 seconds before the end. The normal Left and Right Arrow keys continue to use the configured seek interval.

Version 0.4.0 - September 3, 2026

AI Audio Description — major new feature

- Added “Create AI Audio Description” directly to the Tools menu. Sonarpad analyzes the audio to find spaces without dialogue, generates descriptions with Gemini, and uses the speech engines already available in Sonarpad while avoiding spoken dialogue.

- Improved synchronization between what happens in the video and the generated descriptions, with automatic checks on Gemini timestamps.

- “Enable extended pauses” is disabled by default. It can be enabled for content with heavy dialogue or little available space so longer descriptions can still be inserted.

- Sonarpad can try to recognize characters and use their names. Character catalogs can be kept across episodes of a series to improve continuity.

- Projects can be saved, edited later, and exported again without generating everything again with Gemini.

- If the process is interrupted, Sonarpad keeps its progress and can continue the audio description. If the Gemini quota is exhausted, you can wait, switch model, or stop without losing completed work.

- The window lets you choose language, detail level, Gemini model, speech engine, and voice, and remembers the selected preferences. The module is available in the languages supported by Sonarpad for Mac.

- During generation the interface shows progress, current status, and Cancel; when finished, the MP3 can be opened directly in the internal player.

- Improved compatibility with MKV videos: Sonarpad handles irregular or missing timestamps more reliably and, when possible, skips corrupted packets without stopping the audio-description process.

- Fixed an issue that could cause final MP3 export to fail with videos containing multichannel audio such as Dolby 5.1. Sonarpad now automatically downmixes multichannel audio to stereo when required for MP3 encoding.

- When a video contains multiple audio tracks, Sonarpad asks which track to use before processing. The accessible combo box can be changed with the arrow keys; OK starts the audio description with the selected track, while Cancel closes the window and returns focus to the Sonarpad editor.

- Added a “Show API key” checkbox next to the Gemini key. The key remains hidden by default and is shown only temporarily while the checkbox is enabled; reopening the window always hides it again.

YouTube and streaming

- Significantly improved the YouTube experience by speeding up search and navigation and restoring proper operation.

- Video quality options are now localized: instead of the technical value “best”, Sonarpad shows a clear label in the interface language.

- Sonarpad remembers the last format selected in Save media. For example, if MP4 is selected, MP4 remains preselected the next time the dialog is opened.


Acknowledgements

- Special thanks to Leonardo Graziano and Tiziano Ferraro, who thoroughly tested AI Audio Description and Sonarpad in general, making a valuable contribution to its improvement.

- Special thanks also to the Tecnologia Accessibile group for its support, testing, and suggestions.

Version 0.3.1 - July 16, 2026

- Fixed an issue that prevented Sonarpad from starting when the Radio menu contained favorites, due to invalid wxWidgets menu identifiers.

- Sonarpad is now also available in French, Spanish, Portuguese, Czech and Polish, in addition to Italian and English.

- Added a separate News language setting. This setting is independent of the interface language and allows Sonarpad to use news sources and services tailored to the selected language.

- Added the Weather feature, which lets you search for a city and check current conditions, temperature, precipitation, wind and humidity, as well as forecasts for today, tomorrow or another day.

- Added the Movies in theaters section, with films currently showing, upcoming releases, plot summaries, release dates and, when available, links to trailers.

- Added an accessible calendar to the Tools menu. You can select any date, check holidays, the saint and quote of the day, create reminders and add appointments directly to macOS Calendar.

- Added the Route search feature, which can calculate walking, cycling, driving or wheelchair-accessible routes. You can choose the fastest or shortest route and view the distance, estimated duration and detailed directions.

- Added the Convert media feature, which supports converting audio and video files to several formats, including MP3, M4A, M4B, MP4, AVI, MOV, Opus, OGG, FLAC, WAV and AIFF. You can also create a video from an audio file and an image.

- Added the Speech dictionary. You can define words or expressions that the speech synthesizer should replace while reading, making it possible to correct pronunciations, abbreviations and particular names.

- Expanded the Articles section with Recent articles and Share commands, allowing you to quickly return to recently read content and share articles through the services available on macOS.

- Added Add a news source to the Sonarpad community and Sonarpad community news sources to the Articles menu. You can submit an RSS feed or news website and import sources shared by other users. Sources are added and displayed according to the selected News language.

- Improved news source management. Changing the News language now loads the appropriate default sources without removing sources added personally by the user.

- Expanded radio search with browsing by language, country and city, including complete and localized country names.

- Added the ability to submit a radio station to the Sonarpad community by specifying its name, stream address, language and genre.

- Added radio recording and scheduled radio recording. These actions are available both in search results and favorites, and recordings are saved directly as MP3 files. After opening a radio station, recording can also be started by pressing the letter R.

- Added a list of recently opened text documents to the File menu, making it easier to reopen them quickly.

- Added Read-only mode, which is useful for reading a document without accidentally modifying it.

- Added Book contents for EPUB files that include a table of contents. You can select a chapter and move directly to it.

- Added the option to choose between high-quality Microsoft voices and macOS system voices.

- Added an option to ignore pauses caused by empty lines while reading.

- Added a setting for choosing how many seconds to move forward or backward during media playback.

- Improved the accessibility of windows, menus and controls, with more consistent handling of focus, Enter, Escape and keyboard shortcuts.

- Improved the localization of messages, buttons and confirmation dialogs in all supported languages.

- Fixed an issue that prevented media files from being displayed in the player’s video window.

- Fixed numerous issues affecting stability, media playback, scheduled radio recordings, source management and compilation on macOS.

- Special thanks to Leonardo Graziano, Luca Maianti and the Italian Tecnologia Accessibile group for their continued support and ongoing beta testing.

Version 0.2.9 - May 1, 2026
- Extended YouTube features to Intel Macs and Catalina.
- Greatly improved YouTube search speed.
- Improved YouTube results handling, placing channels and playlists at the top.
- Added the ability to add and remove channels and playlists from favorites.
- Added a Voice preview button in the options.
- Added a Select all button when removing sources.
- Added a progress bar for Wikipedia search.

Version 0.2.8 - April 29, 2026
- Added the Tools menu with two new items: Search and import from Wikipedia and Play streaming audio.
- Search and import from Wikipedia lets you search for and import articles, read them, and save them as audiobooks.
- Play streaming audio can play streaming content, such as YouTube.
- In the streaming search box, you can type any content: the program will search for it and can also open channels and playlists.
- YouTube search is not enabled on Intel Macs due to incompatibility.
- Special thanks to Leonardo Graziano for his continuous support.
- For radio results, added a button to go directly to the selected results page without repeatedly using Go to next page.
- Extended the automatic bookmark feature to text files as well.

Version 0.2.7 - April 28, 2026
- Improved support for text files with diacritics and non-UTF-8 encodings (including support for Chinese characters and other international languages).
- Fixed an issue where typing a comma in a text field incorrectly opened the settings.
- Improved reading speed: long articles are now read faster, and the pause after paragraphs has been removed.
- Added the ability to open JPG files and similar formats with Sonarpad, allowing OCR to be performed on articles sent as images or photos.
- Added the ability to set Sonarpad as the default program.
- Sonarpad can now open not only text files, but also audio and video files, using the MPV player.
- Added an automatic bookmark option: when closing any file, podcast, or media content, Sonarpad will reopen it from the exact position where it was left.
- Radio stations are no longer opened in Safari; they are now played directly through Sonarpad's player.
- Starting with this version, the app is signed and no longer requires any user authorization, making installation simpler.
- Added automatic program updates: Sonarpad now checks, downloads, and updates itself automatically.

Version 0.2.6
- Fixed a wx/macOS bug that could show an error at startup and stabilized the related menus.
- Fixed the Cmd+, shortcut for the Settings menu even when focus is on the editor or other controls.
- When saving an audiobook, focus is now placed correctly on the text field and filenames containing a dot are no longer truncated.
- Added support for Lire OPML files with folder grouping: folders open as submenus and individual sources open in a dedicated dialog.
- Article source reordering now supports the new folder organization system with Open Folder, Root Folder, Move to Folder, and Move Out of Folders controls.

Version 0.2.5
- New custom save dialogs for text and audiobooks on macOS.
- Filename fields now correctly accept Cmd+V, Cmd+A, and standard editing shortcuts.
- The app now remembers the last folder and format used for text and audiobook saves.
- Added audiobook saving in M4A and WAV format.
- Added the Radio menu with language-based search, add to favorites, manual station entry, and favorite editing and reordering.
- Improved article sources added as websites: feed discovery from the page and comments-feed fix.
- macOS release workflow updated to include the Catalina artifact as well.

Version 0.2.4
- Major macOS PDF OCR improvements with the move to pdfium and stronger fallbacks.
- Added M4B export on macOS and improved text saving.
- Improved article source handling and protected refresh when a source returns zero items.
- Improved Edge TTS chunking and retry behavior.
- Added and refined the Catalina build and packaging pipeline.

Version 0.2.2
- Improved macOS PDF loading with clearer feedback and an explicit completion dialog.
- Added alphabetical sorting for article sources.
- Improved PDF text repair and localization.

Version 0.2.1
- Stabilized macOS shortcuts and menu actions for start, pause, stop, and save.
- Improved external podcast episode opening on macOS.
- Fixed macOS settings persistence.
- Hardened Intel/macOS build workflows and Xcode selection.

Version 0.2.0
- First macOS release of Sonarpad Per Mac.
- Text reading, articles, and podcast support with speech synthesis.
- macOS PDF OCR support, update downloads, and dedicated DMG packages.
- Hierarchical podcast categories and the first macOS shortcut work.
